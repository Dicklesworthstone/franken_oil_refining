use forl_stream::energy::FlowEnthalpyPort;
use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory,
    TraceAccount,
};
use forl_thermo_bridge::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricError, CaloricPackage, CaloricPhase,
    CaloricRecords,
};
use forl_thermo_bridge::flash::{FlashError, Phase};
use forl_thermo_bridge::records::HeatRecord;
use forl_thermo_bridge::vapor_pressure::LeeKeslerCard;
use forl_thermo_bridge::{
    EnthalpyReferenceId, FormationEnthalpy, ResidualEnthalpy, SensibleEnthalpy, TotalEnthalpy,
};
use forl_types::{DependencyRef, Digest32, FixKind, ReferenceKind, Refusal, SpeciesToken};
use forl_unitops::cdu::{CutCard, Draw, FeedAccount};
use forl_unitops::separation::{FlashBinding, FlashConditions, MaterialFlashError, PhaseOutlet};
use forl_unitops::thermal_flash::ph::{PhConditions, PhFlashError, flash_inventory_ph};
use forl_unitops::thermal_flash::{ThermalFlashError, flash_inventory_with_energy};
use std::collections::BTreeMap;

const LIGHT: ComponentIx = ComponentIx(0);
const HEAVY: ComponentIx = ComponentIx(1);

fn reference() -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of("fixture", b"ph-energy"))
}

fn total(joules: i64) -> TotalEnthalpy {
    TotalEnthalpy::compose(
        FormationEnthalpy::on_reference(reference(), joules),
        SensibleEnthalpy::on_reference(reference(), 0),
        ResidualEnthalpy::on_reference(reference(), 0),
        reference(),
    )
    .unwrap()
}

fn caloric_card() -> CaloricCard {
    CaloricCard::new(
        reference(),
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
            maximum_pressure_pa: 1e6,
        },
    )
    .unwrap()
}

fn pressure_card() -> LeeKeslerCard {
    LeeKeslerCard::new(510.0, 3e6, 0.3, 300.0, 495.0).unwrap()
}

struct Fixture {
    layout: ComponentLayout,
    weights: AtomicWeights,
    feed: StreamInventory,
    bindings: BTreeMap<ComponentIx, FlashBinding>,
    caloric: CaloricPackage,
}

impl Fixture {
    fn new(pure: bool) -> Self {
        let source = DependencyRef {
            kind: ReferenceKind::parse("fixture").unwrap(),
            digest: reference().0,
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
        let weights = AtomicWeights::new(
            source.digest,
            &[
                (1, 1_000_000),
                (6, 12_000_000),
                (11, 23_000_000),
                (17, 35_000_000),
            ],
        )
        .unwrap();
        let n = if pure { 1 } else { 2 };
        let feed = StreamInventory::new(
            &layout,
            (0..n).map(|i| {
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
            (LIGHT, FlashBinding::Defined(pressure_card())),
            (
                HEAVY,
                FlashBinding::Defined(
                    LeeKeslerCard::new(620.0, 2.1e6, 0.49, 300.0, 495.0).unwrap(),
                ),
            ),
        ]);
        let caloric = CaloricPackage::new(
            &layout,
            reference(),
            BTreeMap::from([(LIGHT, caloric_card()), (HEAVY, caloric_card())]),
            BTreeMap::new(),
        )
        .unwrap();
        Self {
            layout,
            weights,
            feed,
            bindings,
            caloric,
        }
    }

    fn pt(&self, t: f64, p: f64) -> forl_unitops::thermal_flash::ThermalFlash {
        flash_inventory_with_energy(
            &self.layout,
            &self.feed,
            &self.weights,
            &self.bindings,
            &BTreeMap::new(),
            &self.caloric,
            FlashConditions {
                temperature_k: t,
                pressure_pa: p,
                beta_tolerance: 1e-12,
                iterations: 48,
                recovery_denominator: 1_000_000,
            },
        )
        .unwrap()
    }

    fn ph(
        &self,
        c: PhConditions,
    ) -> Result<forl_unitops::thermal_flash::ph::PhFlash, PhFlashError> {
        flash_inventory_ph(
            &self.layout,
            &self.feed,
            &self.weights,
            &self.bindings,
            &BTreeMap::new(),
            &self.caloric,
            c,
        )
    }
}

fn conditions(target: TotalEnthalpy) -> PhConditions {
    PhConditions {
        target,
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

#[test]
fn mixture_round_trip_recovers_temperature_and_closes_material_and_energy() {
    let f = Fixture::new(false);
    let expected = f.pt(390.0, 100_000.0);
    assert_eq!(expected.material.equilibrium.phase, Phase::TwoPhase);
    let result = f.ph(conditions(expected.total_enthalpy)).unwrap();
    assert_eq!(result.residual_j, 0);
    assert!((result.temperature_k - 390.0).abs() < 0.02);
    assert_eq!(result.flash.material.equilibrium.phase, Phase::TwoPhase);
    assert!(result.saturation.is_none());
    assert_eq!(
        StreamInventory::mix(
            &f.layout,
            &[result.flash.material.liquid, result.flash.material.vapor]
        )
        .unwrap(),
        f.feed
    );
    // Re-solving the same immutable problem reproduces the accepted state.
    let again = f.ph(conditions(expected.total_enthalpy)).unwrap();
    assert_eq!(again.temperature_k, result.temperature_k);
    assert_eq!(again.iterations, result.iterations);
}

#[test]
fn subcooled_and_superheated_targets_return_single_phases() {
    let f = Fixture::new(false);
    for (temperature, phase) in [(310.0, Phase::Liquid), (480.0, Phase::Vapor)] {
        let target = f.pt(temperature, 100_000.0);
        assert_eq!(target.material.equilibrium.phase, phase);
        let result = f.ph(conditions(target.total_enthalpy)).unwrap();
        assert_eq!(result.flash.material.equilibrium.phase, phase);
        assert_eq!(result.residual_j, 0);
        assert!((result.temperature_k - temperature).abs() < 0.02);
    }
}

#[test]
fn pure_component_energy_determines_forty_percent_vapor_at_saturation() {
    let f = Fixture::new(true);
    let pressure = pressure_card().saturation_pressure_pa(375.0).unwrap();
    let pt = flash_inventory_with_energy(
        &f.layout,
        &f.feed,
        &f.weights,
        &f.bindings,
        &BTreeMap::new(),
        &f.caloric,
        FlashConditions {
            temperature_k: 375.0,
            pressure_pa: pressure,
            beta_tolerance: 1e-12,
            iterations: 48,
            recovery_denominator: 100,
        },
    );
    assert!(matches!(
        pt,
        Err(ThermalFlashError::Material(
            MaterialFlashError::Equilibrium(FlashError::IndeterminatePhase)
        ))
    ));
    // 86 g × [-2 MJ/kg + 2500 J/kg/K × 75 K + 0.4 × 300 kJ/kg].
    let result = f
        .ph(PhConditions {
            pressure_pa: pressure,
            maximum_temperature_k: 450.0,
            recovery_denominator: 100,
            ..conditions(total(-145_555))
        })
        .unwrap();
    assert_eq!((result.temperature_k, result.residual_j), (375.0, 0));
    assert_eq!(result.flash.material.equilibrium.phase, Phase::TwoPhase);
    assert_eq!(
        result.flash.material.vapor.rows()[&LIGHT],
        MaterialAmount::Species {
            umol: 400_000,
            carry_nmol: 0
        }
    );
    let receipt = result.saturation.unwrap();
    assert_eq!(
        (
            receipt.lower_temperature_k,
            receipt.upper_temperature_k,
            receipt.pressure_residual_pa
        ),
        (375.0, 375.0, 0.0)
    );
    assert_eq!(
        (receipt.vapor_weight, receipt.recovery_denominator),
        (40, 100)
    );
}

#[test]
fn saturated_recovery_preserves_bypass_stock_and_explicit_traces() {
    let mut f = Fixture::new(false);
    let salt = TraceAccount::SodiumChloride;
    f.feed = StreamInventory::new(
        &f.layout,
        f.feed.rows().iter().map(|(&ix, &amount)| (ix, amount)),
        [(salt, 1000)],
    )
    .unwrap();
    f.bindings
        .insert(HEAVY, FlashBinding::Bypass(PhaseOutlet::Liquid));
    f.caloric = CaloricPackage::new(
        &f.layout,
        reference(),
        BTreeMap::from([(LIGHT, caloric_card()), (HEAVY, caloric_card())]),
        BTreeMap::from([(salt, caloric_card())]),
    )
    .unwrap();
    let pressure = pressure_card().saturation_pressure_pa(375.0).unwrap();
    let split = CutCard::new(
        &f.layout,
        [
            (FeedAccount::Component(LIGHT), [2, 0, 0, 0, 0, 3, 0]),
            (
                FeedAccount::Component(HEAVY),
                Draw::AtmosphericResidue.exclusive(),
            ),
            (
                FeedAccount::FreeTrace(salt),
                Draw::AtmosphericResidue.exclusive(),
            ),
        ],
    )
    .unwrap()
    .run(&f.layout, &f.feed)
    .unwrap();
    let h = |port, phase| {
        f.caloric
            .evaluate(
                &f.layout,
                split.stream(port),
                &f.weights,
                375.0,
                pressure,
                phase,
            )
            .unwrap()
            .enthalpy
    };
    let target = TotalEnthalpy::sum(
        reference(),
        &[
            h(Draw::OffGas, CaloricPhase::Vapor),
            h(Draw::AtmosphericResidue, CaloricPhase::Liquid),
        ],
    )
    .unwrap();
    let result = flash_inventory_ph(
        &f.layout,
        &f.feed,
        &f.weights,
        &f.bindings,
        &BTreeMap::from([(salt, PhaseOutlet::Liquid)]),
        &f.caloric,
        PhConditions {
            target,
            pressure_pa: pressure,
            maximum_temperature_k: 450.0,
            recovery_denominator: 100,
            ..conditions(target)
        },
    )
    .unwrap();
    assert_eq!(result.residual_j, 0);
    assert_eq!(result.flash.material.liquid.traces()[&salt], 1000);
    assert_eq!(
        result.flash.material.liquid.rows()[&HEAVY],
        f.feed.rows()[&HEAVY]
    );
    assert_eq!(
        StreamInventory::mix(
            &f.layout,
            &[result.flash.material.liquid, result.flash.material.vapor]
        )
        .unwrap(),
        f.feed
    );
}

#[test]
fn pure_component_saturation_brackets_and_both_sensible_branches_are_solved() {
    let f = Fixture::new(true);
    let pressure = pressure_card().saturation_pressure_pa(373.2).unwrap();
    let c = PhConditions {
        pressure_pa: pressure,
        maximum_temperature_k: 450.0,
        recovery_denominator: 100,
        ..conditions(total(-145_942))
    };
    let result = f.ph(c).unwrap();
    let bracket = result.saturation.unwrap();
    assert!(bracket.lower_temperature_k <= 373.2);
    assert!(bracket.upper_temperature_k >= 373.2);
    assert!(
        bracket.upper_temperature_k - bracket.lower_temperature_k
            <= c.saturation_temperature_tolerance_k
    );
    assert_eq!((result.residual_j, bracket.vapor_weight), (0, 40));
    for (temperature, phase) in [(330.0, Phase::Liquid), (430.0, Phase::Vapor)] {
        let target = f.pt(temperature, pressure).total_enthalpy;
        let result = f.ph(PhConditions { target, ..c }).unwrap();
        assert!((result.temperature_k - temperature).abs() < 0.02);
        assert_eq!(result.flash.material.equilibrium.phase, phase);
        assert_eq!(result.residual_j, 0);
    }
    let target = f.pt(330.0, pressure).total_enthalpy;
    let liquid = f
        .ph(PhConditions {
            target,
            maximum_temperature_k: 350.0,
            ..c
        })
        .unwrap();
    assert_eq!(liquid.flash.material.equilibrium.phase, Phase::Liquid);
    assert!(liquid.saturation.is_none());
}

#[test]
fn endpoints_and_zero_flow_need_no_bisection_work() {
    let f = Fixture::new(false);
    for temperature in [300.0, 495.0] {
        let target = f.pt(temperature, 100_000.0).total_enthalpy;
        let result = f
            .ph(PhConditions {
                iterations: 0,
                ..conditions(target)
            })
            .unwrap();
        assert_eq!(
            (result.temperature_k, result.iterations, result.residual_j),
            (temperature, 0, 0)
        );
    }
    let mut empty = Fixture::new(false);
    empty.feed = StreamInventory::new(&empty.layout, [], []).unwrap();
    let result = empty
        .ph(PhConditions {
            iterations: 0,
            ..conditions(total(0))
        })
        .unwrap();
    assert_eq!(result.flash.material.equilibrium.phase, Phase::NoFlow);
    assert_eq!(result.iterations, 0);
    assert_eq!(result.temperature_k, 300.0);
    assert!(matches!(
        empty.ph(conditions(total(1))),
        Err(PhFlashError::OutsideBracket {
            lower_j: 0,
            upper_j: 0,
            ..
        })
    ));
}

#[test]
fn saturated_endpoint_and_integer_resolution_are_explicit() {
    let f = Fixture::new(true);
    let pressure = pressure_card().saturation_pressure_pa(375.0).unwrap();
    let liquid = f
        .caloric
        .evaluate(
            &f.layout,
            &f.feed,
            &f.weights,
            375.0,
            pressure,
            CaloricPhase::Liquid,
        )
        .unwrap()
        .enthalpy;
    let result = f
        .ph(PhConditions {
            pressure_pa: pressure,
            minimum_temperature_k: 375.0,
            maximum_temperature_k: 450.0,
            iterations: 0,
            ..conditions(liquid)
        })
        .unwrap();
    assert_eq!((result.temperature_k, result.iterations), (375.0, 0));
    assert_eq!(result.saturation.unwrap().vapor_weight, 0);
    assert!(matches!(
        f.ph(PhConditions {
            pressure_pa: pressure,
            maximum_temperature_k: 450.0,
            recovery_denominator: 1,
            ..conditions(total(-145_555))
        }),
        Err(PhFlashError::EnergyResolutionLimit { .. })
    ));
}

#[test]
fn impossible_target_bad_domain_budget_and_reference_are_refused() {
    let f = Fixture::new(false);
    let low = f
        .pt(300.0, 100_000.0)
        .total_enthalpy
        .flow_enthalpy_on(reference())
        .unwrap();
    let error = f.ph(conditions(total(low - 1))).unwrap_err();
    assert!(matches!(error, PhFlashError::OutsideBracket { .. }));
    assert_eq!(error.refusal_code(), Some(923));
    let target = f.pt(390.0, 100_000.0).total_enthalpy;
    assert_eq!(
        f.ph(PhConditions {
            iterations: 0,
            ..conditions(target)
        })
        .unwrap_err(),
        PhFlashError::IterationBudget
    );
    assert!(matches!(
        f.ph(PhConditions {
            minimum_temperature_k: 299.0,
            ..conditions(target)
        }),
        Err(PhFlashError::Thermal(_))
    ));
    assert_eq!(
        f.ph(PhConditions {
            maximum_temperature_k: f64::NAN,
            ..conditions(target)
        })
        .unwrap_err(),
        PhFlashError::InvalidConditions
    );
    let foreign = EnthalpyReferenceId(Digest32::of("fixture", b"foreign"));
    let target = TotalEnthalpy::compose(
        FormationEnthalpy::on_reference(foreign, 0),
        SensibleEnthalpy::on_reference(foreign, 0),
        ResidualEnthalpy::on_reference(foreign, 0),
        foreign,
    )
    .unwrap();
    assert!(matches!(
        f.ph(conditions(target)),
        Err(PhFlashError::Reference(_))
    ));
}

/// 86 g at the boiling point of 375 K: 86 g x (-2 MJ/kg + 2500 J/kg/K x 75 K) = -155,875 J as liquid, 86 g x 300 kJ/kg = 25,800 J more as vapor. Both ends
/// and what lies between them close without a residual.
#[test]
fn boiling_liquid_saturated_vapor_and_a_mixture_close_at_the_boiling_point() {
    let f = Fixture::new(true);
    let pressure = pressure_card().saturation_pressure_pa(375.0).unwrap();
    for (target, phase, vapor_weight) in [
        (-155_875, Phase::Liquid, 0),
        (-145_555, Phase::TwoPhase, 40),
        (-130_075, Phase::Vapor, 100),
    ] {
        let result = f
            .ph(PhConditions {
                pressure_pa: pressure,
                maximum_temperature_k: 450.0,
                recovery_denominator: 100,
                ..conditions(total(target))
            })
            .unwrap();
        assert_eq!((result.temperature_k, result.residual_j), (375.0, 0));
        assert_eq!(result.saturation.unwrap().vapor_weight, vapor_weight);
        let material = result.flash.material;
        assert_eq!(material.equilibrium.phase, phase);
        let share = |weight: u64| {
            (weight > 0).then_some(MaterialAmount::Species {
                umol: 10_000 * weight as i64,
                carry_nmol: 0,
            })
        };
        let light = |stream: &StreamInventory| stream.rows().get(&LIGHT).copied();
        assert_eq!(light(&material.vapor), share(vapor_weight));
        assert_eq!(light(&material.liquid), share(100 - vapor_weight));
    }
}

/// A card that knows only the liquid has no enthalpy for the vapor above it, and none is made up.
#[test]
fn a_phase_that_the_card_does_not_have_is_refused() {
    let mut f = Fixture::new(true);
    let liquid = HeatRecord::line(20.0, 0.0, [300.0, 495.0]).unwrap();
    let records = CaloricRecords {
        kg_per_mol: 0.086,
        liquid: Some(liquid),
        vapor: None,
    };
    let card = CaloricCard::from_records(reference(), records, [1000.0, 1e6]).unwrap();
    f.caloric = CaloricPackage::new(
        &f.layout,
        reference(),
        BTreeMap::from([(LIGHT, card), (HEAVY, card)]),
        BTreeMap::new(),
    )
    .unwrap();
    let error = f.ph(conditions(total(0))).unwrap_err();
    // The search for a temperature passes on the code of what refused below it.
    assert_eq!(error.refusal_code(), Some(106));
    let PhFlashError::Thermal(ThermalFlashError::Caloric(cause)) = error else {
        panic!("the vapor got an enthalpy from somewhere");
    };
    assert_eq!(cause, CaloricError::MissingPhase(CaloricPhase::Vapor));
    assert_eq!(cause.refusal_code(), Some(106));
}

/// Neither less energy than the coldest state has nor more than the hottest has a temperature between them.
#[test]
fn a_target_outside_the_bracket_exits_with_three() {
    let f = Fixture::new(false);
    let [low, high] = [300.0, 495.0].map(|temperature| {
        let state = f.pt(temperature, 100_000.0);
        state.total_enthalpy.flow_enthalpy_on(reference()).unwrap()
    });
    for target_j in [low - 1, high + 1] {
        let error = f.ph(conditions(total(target_j))).unwrap_err();
        assert_eq!(
            error,
            PhFlashError::OutsideBracket {
                target_j,
                lower_j: low,
                upper_j: high
            }
        );
        assert_eq!(error.refusal_code(), Some(923));
        let refusal = Refusal::new(923, None, "forl-unitops", format!("{error:?}")).unwrap();
        assert_eq!(refusal.key(), "flash_not_bracketed");
        assert_eq!(refusal.exit().value(), 3);
        assert_eq!(refusal.fix(), &FixKind::NarrowDomain);
    }
}
