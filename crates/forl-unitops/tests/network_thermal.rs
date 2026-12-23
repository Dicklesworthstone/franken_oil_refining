//! Synthetic caloric fixtures exercise composition, not refinery qualification.
use forl_balance::energy::{EnergyStep, audit_energy};
use forl_thermo_bridge::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_thermo_bridge::vapor_pressure::LeeKeslerCard;
use forl_unitops::network::thermal::{
    PhFlashSettings, PtFlashSettings, ThermalFlashKernel, ThermalFlashModel, ThermalKernelError,
};
use forl_unitops::network::*;
use forl_unitops::separation::{FlashBinding, FlashConditions, PhaseOutlet};
use forl_unitops::thermal_flash::ph::PhFlashError;
use forl_unitops::thermal_flash::{ThermalFlash, flash_inventory_with_energy};
use std::collections::BTreeMap;

const LIGHT: ComponentIx = ComponentIx(0);
const HEAVY: ComponentIx = ComponentIx(1);

fn reference() -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of("fixture", b"network-thermal-reference"))
}

fn source_card(tolerance: i64) -> EnergyCard {
    EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse("card:test:l1:network-thermal@0.1.0").unwrap(),
            digest: Digest32::of("fixture", b"network-thermal-source"),
        },
        reference(),
        tolerance,
    )
    .unwrap()
}

fn caloric_card(anchor: f64) -> CaloricCard {
    CaloricCard::new(
        reference(),
        CaloricCoefficients {
            reference_temperature_k: 300.0,
            liquid_reference_j_per_kg: anchor,
            vaporization_at_reference_j_per_kg: 300_000.0,
            liquid_cp_j_per_kg_k: 2500.0,
            vapor_cp_j_per_kg_k: 2500.0,
        },
        CaloricDomain {
            minimum_temperature_k: 300.0,
            maximum_temperature_k: 495.0,
            minimum_pressure_pa: 1000.0,
            maximum_pressure_pa: 1e6,
        },
    )
    .unwrap()
}

struct Fixture {
    layout: ComponentLayout,
    weights: AtomicWeights,
    inventory: StreamInventory,
    caloric: CaloricPackage,
    bindings: BTreeMap<ComponentIx, FlashBinding>,
}

impl Fixture {
    fn new() -> Self {
        let revision = DependencyRef {
            kind: ReferenceKind::parse("fixture").unwrap(),
            digest: Digest32::of("fixture", b"network-thermal-material"),
        };
        let layout = ComponentLayout::new(
            revision.clone(),
            [("fixture.light", 14, 6), ("fixture.heavy", 22, 10)]
                .into_iter()
                .enumerate()
                .map(|(index, (name, hydrogen, carbon))| {
                    (
                        ComponentIx(index as u32),
                        ComponentKind::DefinedSpecies {
                            species: SpeciesToken::parse(name).unwrap(),
                            atoms: vec![(1, hydrogen), (6, carbon)].into(),
                            standard_state: ReferenceKind::parse("fixture").unwrap(),
                        },
                    )
                })
                .collect(),
        )
        .unwrap();
        let weights =
            AtomicWeights::new(revision.digest, &[(1, 1_000_000), (6, 12_000_000)]).unwrap();
        let inventory = StreamInventory::new(
            &layout,
            [LIGHT, HEAVY].map(|ix| {
                (
                    ix,
                    MaterialAmount::Species {
                        umol: 1_000_000,
                        carry_nmol: 0,
                    },
                )
            }),
            [],
        )
        .unwrap();
        let caloric = CaloricPackage::new(
            &layout,
            reference(),
            BTreeMap::from([
                (LIGHT, caloric_card(-2_000_000.0)),
                (HEAVY, caloric_card(-2_000_000.0)),
            ]),
            BTreeMap::new(),
        )
        .unwrap();
        let bindings = BTreeMap::from([
            (
                LIGHT,
                FlashBinding::Defined(LeeKeslerCard::new(510.0, 3e6, 0.3, 300.0, 495.0).unwrap()),
            ),
            (
                HEAVY,
                FlashBinding::Defined(
                    LeeKeslerCard::new(620.0, 2.1e6, 0.49, 300.0, 495.0).unwrap(),
                ),
            ),
        ]);
        Self {
            layout,
            weights,
            inventory,
            caloric,
            bindings,
        }
    }

    fn model(&self) -> ThermalFlashModel<'_> {
        ThermalFlashModel {
            weights: &self.weights,
            caloric: &self.caloric,
            bindings: self.bindings.clone(),
            free_traces: BTreeMap::new(),
        }
    }

    fn input(&self, temperature: f64, phase: CaloricPhase) -> ProcessStream {
        ProcessStream {
            inventory: self.inventory.clone(),
            enthalpy: self
                .caloric
                .evaluate(
                    &self.layout,
                    &self.inventory,
                    &self.weights,
                    temperature,
                    100_000.0,
                    phase,
                )
                .unwrap()
                .enthalpy,
        }
    }

    fn expected(&self) -> ThermalFlash {
        flash_inventory_with_energy(
            &self.layout,
            &self.inventory,
            &self.weights,
            &self.bindings,
            &BTreeMap::new(),
            &self.caloric,
            pt().conditions,
        )
        .unwrap()
    }
}

fn pt() -> PtFlashSettings {
    PtFlashSettings {
        conditions: FlashConditions {
            temperature_k: 390.0,
            pressure_pa: 100_000.0,
            beta_tolerance: 1e-12,
            iterations: 48,
            recovery_denominator: 1_000_000,
        },
        minimum_heat_into_unit_j: -1_000_000,
        maximum_heat_into_unit_j: 1_000_000,
    }
}

fn ph(heat: i64) -> PhFlashSettings {
    PhFlashSettings {
        heat_into_unit_j: heat,
        pressure_pa: 100_000.0,
        minimum_temperature_k: 300.0,
        maximum_temperature_k: 495.0,
        saturation_temperature_tolerance_k: 1e-9,
        enthalpy_tolerance_j: 0,
        iterations: 160,
        beta_tolerance: 1e-12,
        flash_iterations: 48,
        recovery_denominator: 1_000_000,
    }
}

fn residual(kernel: &ThermalFlashKernel<'_>, input: &ProcessStream, out: &KernelOutput) -> i64 {
    audit_energy(
        &kernel.spec().card,
        &EnergyStep {
            inlets: &[input],
            outlets: &[&out.outlets[0], &out.outlets[1]],
            heat_into_unit_j: out.heat_into_unit_j,
            ..EnergyStep::default()
        },
    )
    .unwrap()
    .residual_j
}

#[test]
fn pt_uses_characterized_phase_energy_and_stable_liquid_vapor_ports() {
    let f = Fixture::new();
    let inlet = f.input(300.0, CaloricPhase::Liquid);
    let expected = f.expected();
    let kernel = ThermalFlashKernel::pt(source_card(0), &f.layout, f.model(), pt()).unwrap();
    let out = kernel
        .evaluate(&f.layout, std::slice::from_ref(&inlet), &[])
        .unwrap();
    assert_eq!(kernel.spec().rung, Rung::L1);
    assert_eq!(
        (kernel.spec().inlet_count, kernel.spec().outlet_count),
        (1, 2)
    );
    assert_eq!(
        (kernel.spec().holdup_count, kernel.spec().sink_count),
        (0, 0)
    );
    assert_eq!(out.outlets[0].inventory, expected.material.liquid);
    assert_eq!(out.outlets[1].inventory, expected.material.vapor);
    assert_eq!(out.outlets[0].enthalpy, expected.liquid_energy.enthalpy);
    assert_eq!(out.outlets[1].enthalpy, expected.vapor_energy.enthalpy);
    assert_eq!(
        out.heat_into_unit_j,
        expected.required_heat_from(&inlet).unwrap()
    );
    assert!(out.heat_into_unit_j > 0);
    assert_eq!(out.apportionment_receipts, expected.material.receipts);
    assert!(out.closing_holdup.is_empty() && out.sinks.is_empty());
    assert!(out.reaction_extents.is_empty() && out.trace_extents_nmol.is_empty());
    assert_eq!(
        StreamInventory::mix(
            &f.layout,
            &[
                out.outlets[0].inventory.clone(),
                out.outlets[1].inventory.clone(),
            ]
        )
        .unwrap(),
        f.inventory,
    );
    assert_eq!(residual(&kernel, &inlet, &out), 0);
}

#[test]
fn pt_refuses_insufficient_utility_and_preserves_cooling_sign() {
    let f = Fixture::new();
    let inlet = f.input(300.0, CaloricPhase::Liquid);
    let required = f.expected().required_heat_from(&inlet).unwrap();
    let mut settings = pt();
    settings.maximum_heat_into_unit_j = required - 1;
    let kernel = ThermalFlashKernel::pt(source_card(0), &f.layout, f.model(), settings).unwrap();
    let error = kernel.evaluate(&f.layout, &[inlet], &[]).unwrap_err();
    assert!(
        matches!(error, ThermalKernelError::DutyOutsideLimits { required_j, .. } if required_j == required)
    );
    assert_eq!(error.refusal_code(), Some(110));

    let hot = f.input(450.0, CaloricPhase::Vapor);
    let cooling = ThermalFlashKernel::pt(source_card(0), &f.layout, f.model(), pt()).unwrap();
    let out = cooling
        .evaluate(&f.layout, std::slice::from_ref(&hot), &[])
        .unwrap();
    assert!(out.heat_into_unit_j < 0);
    assert_eq!(residual(&cooling, &hot, &out), 0);
}

#[test]
fn ph_solves_actual_inlet_plus_prescribed_heat_and_closes_material() {
    let f = Fixture::new();
    let inlet = f.input(300.0, CaloricPhase::Liquid);
    let heat = f.expected().required_heat_from(&inlet).unwrap();
    let kernel = ThermalFlashKernel::ph(source_card(0), &f.layout, f.model(), ph(heat)).unwrap();
    let out = kernel
        .evaluate(&f.layout, std::slice::from_ref(&inlet), &[])
        .unwrap();
    assert_eq!(out.heat_into_unit_j, heat);
    assert_eq!(residual(&kernel, &inlet, &out), 0);
    assert_eq!(
        StreamInventory::mix(
            &f.layout,
            &[
                out.outlets[0].inventory.clone(),
                out.outlets[1].inventory.clone(),
            ]
        )
        .unwrap(),
        f.inventory,
    );
    let again = kernel.evaluate(&f.layout, &[inlet], &[]).unwrap();
    assert_eq!(out, again);
}

#[test]
fn ph_keeps_numerical_residual_visible_instead_of_adjusting_prescribed_duty() {
    let f = Fixture::new();
    let inlet = f.input(300.0, CaloricPhase::Liquid);
    let mut model = f.model();
    model.bindings = [LIGHT, HEAVY]
        .map(|ix| (ix, FlashBinding::Bypass(PhaseOutlet::Liquid)))
        .into();
    let mut settings = ph(1);
    settings.enthalpy_tolerance_j = 3;
    let kernel = ThermalFlashKernel::ph(source_card(3), &f.layout, model, settings).unwrap();
    let out = kernel
        .evaluate(&f.layout, std::slice::from_ref(&inlet), &[])
        .unwrap();
    // The lower endpoint is within 3 J of target; its physical energy is retained.
    assert_eq!(out.outlets[0].enthalpy, inlet.enthalpy);
    assert_eq!(out.outlets[1].flow_enthalpy_on(reference()).unwrap(), 0);
    assert_eq!(out.heat_into_unit_j, 1);
    assert_eq!(residual(&kernel, &inlet, &out), 1);
}

#[test]
fn ph_relays_solver_budget_and_bracket_refusals() {
    let f = Fixture::new();
    let inlet = f.input(300.0, CaloricPhase::Liquid);
    let mut settings = ph(f.expected().required_heat_from(&inlet).unwrap());
    settings.iterations = 0;
    let kernel = ThermalFlashKernel::ph(source_card(0), &f.layout, f.model(), settings).unwrap();
    let error = kernel
        .evaluate(&f.layout, std::slice::from_ref(&inlet), &[])
        .unwrap_err();
    assert!(matches!(
        error,
        ThermalKernelError::Ph(PhFlashError::IterationBudget)
    ));
    assert_eq!(error.refusal_code(), Some(107));

    let outside =
        ThermalFlashKernel::ph(source_card(0), &f.layout, f.model(), ph(1_000_000_000)).unwrap();
    let error = outside.evaluate(&f.layout, &[inlet], &[]).unwrap_err();
    assert!(matches!(
        error,
        ThermalKernelError::Ph(PhFlashError::OutsideBracket { .. })
    ));
    assert_eq!(error.refusal_code(), Some(923));
}

#[test]
fn configuration_pins_actual_property_tables_routes_and_operating_point() {
    let f = Fixture::new();
    let fingerprint = |model, settings| {
        ThermalFlashKernel::pt(source_card(0), &f.layout, model, settings)
            .unwrap()
            .spec()
            .card
            .unit_card()
            .digest
    };
    let base = fingerprint(f.model(), pt());
    assert_eq!(base, fingerprint(f.model(), pt()));
    let mut settings = pt();
    settings.conditions.temperature_k += 1.0;
    assert_ne!(base, fingerprint(f.model(), settings));
    settings = pt();
    settings.maximum_heat_into_unit_j -= 1;
    assert_ne!(base, fingerprint(f.model(), settings));
    settings = pt();
    settings.conditions.iterations -= 1;
    assert_ne!(base, fingerprint(f.model(), settings));

    let mut model = f.model();
    model
        .bindings
        .insert(LIGHT, FlashBinding::Bypass(PhaseOutlet::Liquid));
    assert_ne!(base, fingerprint(model, pt()));
    let mut model = f.model();
    model.bindings.insert(
        LIGHT,
        FlashBinding::Defined(LeeKeslerCard::new(511.0, 3e6, 0.3, 300.0, 495.0).unwrap()),
    );
    assert_ne!(base, fingerprint(model, pt()));
    let mut model = f.model();
    model
        .free_traces
        .insert(TraceAccount::SodiumChloride, PhaseOutlet::Liquid);
    assert_ne!(base, fingerprint(model, pt()));

    let changed_weights =
        AtomicWeights::new(f.weights.revision(), &[(1, 1_000_001), (6, 12_000_000)]).unwrap();
    let mut model = f.model();
    model.weights = &changed_weights;
    assert_ne!(base, fingerprint(model, pt()));

    let changed_caloric = CaloricPackage::new(
        &f.layout,
        reference(),
        BTreeMap::from([
            (LIGHT, caloric_card(-2_000_001.0)),
            (HEAVY, caloric_card(-2_000_000.0)),
        ]),
        BTreeMap::new(),
    )
    .unwrap();
    let mut model = f.model();
    model.caloric = &changed_caloric;
    assert_ne!(base, fingerprint(model, pt()));

    let a = ThermalFlashKernel::ph(source_card(0), &f.layout, f.model(), ph(0)).unwrap();
    let b = ThermalFlashKernel::ph(source_card(0), &f.layout, f.model(), ph(1)).unwrap();
    assert_ne!(a.spec().card, b.spec().card);
}

#[test]
fn inputs_enforce_shape_reference_layout_and_no_holdups() {
    let f = Fixture::new();
    let kernel = ThermalFlashKernel::pt(source_card(0), &f.layout, f.model(), pt()).unwrap();
    assert!(matches!(
        kernel.evaluate(&f.layout, &[], &[]),
        Err(ThermalKernelError::Network(
            NetworkKernelError::InputCount { .. }
        )),
    ));
    let inlet = f.input(300.0, CaloricPhase::Liquid);
    let holdup = ProcessHoldup {
        inventory: inlet.inventory.clone(),
        energy: StoredInternalEnergy::from_total_enthalpy(inlet.enthalpy, 0).unwrap(),
    };
    assert!(matches!(
        kernel.evaluate(&f.layout, std::slice::from_ref(&inlet), &[holdup]),
        Err(ThermalKernelError::Network(
            NetworkKernelError::InputCount { .. }
        )),
    ));
    let other_layout = ComponentLayout::new(
        DependencyRef {
            kind: ReferenceKind::parse("fixture").unwrap(),
            digest: Digest32::of("fixture", b"other-layout"),
        },
        f.layout.slots().to_vec(),
    )
    .unwrap();
    assert!(matches!(
        kernel.evaluate(&other_layout, std::slice::from_ref(&inlet), &[]),
        Err(ThermalKernelError::Network(NetworkKernelError::Inventory(
            InventoryError::LayoutMismatch
        ))),
    ));
    let foreign = EnthalpyReferenceId(Digest32::of("fixture", b"foreign"));
    let mut bad = inlet;
    bad.enthalpy = TotalEnthalpy::sum(foreign, &[]).unwrap();
    let error = kernel.evaluate(&f.layout, &[bad], &[]).unwrap_err();
    assert_eq!(error.refusal_code(), Some(924));
    assert_eq!(error.subcase(), Some(EnergyReferenceMismatch::SUBCASE));
}

#[test]
fn empty_streams_need_zero_energy_and_zero_prescribed_heat() {
    let f = Fixture::new();
    let empty = ProcessStream {
        inventory: StreamInventory::new(&f.layout, [], []).unwrap(),
        enthalpy: TotalEnthalpy::sum(reference(), &[]).unwrap(),
    };
    for mode in [
        ThermalFlashKernel::pt(source_card(0), &f.layout, f.model(), pt()).unwrap(),
        ThermalFlashKernel::ph(source_card(0), &f.layout, f.model(), ph(0)).unwrap(),
    ] {
        let out = mode
            .evaluate(&f.layout, std::slice::from_ref(&empty), &[])
            .unwrap();
        assert!(out.outlets.iter().all(|s| s.inventory.rows().is_empty()));
        assert_eq!(out.heat_into_unit_j, 0);
        assert_eq!(residual(&mode, &empty, &out), 0);
        let mut bad = empty.clone();
        bad.enthalpy = bad.enthalpy.add_heat(1).unwrap();
        assert!(matches!(
            mode.evaluate(&f.layout, &[bad], &[]),
            Err(ThermalKernelError::EnergyOnEmptyInlet(1)),
        ));
    }
    let heated = ThermalFlashKernel::ph(source_card(0), &f.layout, f.model(), ph(1)).unwrap();
    assert!(matches!(
        heated.evaluate(&f.layout, &[empty], &[]),
        Err(ThermalKernelError::HeatWithoutMaterial(1)),
    ));
}

#[test]
fn admission_checks_numerical_allowance_and_finite_settings() {
    let f = Fixture::new();
    let mut settings = ph(0);
    settings.enthalpy_tolerance_j = 1;
    assert!(matches!(
        ThermalFlashKernel::ph(source_card(0), &f.layout, f.model(), settings),
        Err(ThermalKernelError::SolverToleranceExceedsCard { .. }),
    ));
    let mut settings = pt();
    settings.conditions.temperature_k = f64::NAN;
    assert!(matches!(
        ThermalFlashKernel::pt(source_card(0), &f.layout, f.model(), settings),
        Err(ThermalKernelError::InvalidSettings),
    ));
    let foreign = EnergyCard::new(
        source_card(0).unit_card().clone(),
        EnthalpyReferenceId(Digest32::of("fixture", b"foreign-card")),
        0,
    )
    .unwrap();
    assert!(matches!(
        ThermalFlashKernel::pt(foreign, &f.layout, f.model(), pt()),
        Err(ThermalKernelError::Reference(_)),
    ));
}
