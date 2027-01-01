//! Native FCC regressions with independent material and first-law witnesses.
//! Supplied fixture calorics are not calibrated to the reduced heat model.
#[path = "support/fcc_network.rs"]
mod material;

use forl_balance::closure::StepMaterials;
use forl_balance::energy::EnergyStep;
use forl_balance::guard::ScheduledStep;
use forl_balance::unit_step::{UnitStep, UnitStepError, UnitStepReceipt, audit_unit_step};
use forl_unitops::fcc::network::{FccKernel, FccKernelError, FccOperation, FccSpecies};
use forl_unitops::fcc::{FccL1Card, RegeneratorMode, RiserContact};
use forl_unitops::network::*;
use material::*;

fn species() -> FccSpecies {
    FccSpecies {
        feed: OIL,
        hydrocarbon_products: HYDROCARBONS,
        oxygen: O2,
        nitrogen: N2,
        water: H2O,
        carbon_dioxide: CO2,
        carbon_monoxide: CO,
        sulfur_dioxide: SO2,
    }
}

fn operation() -> FccOperation {
    FccOperation {
        rot_k: 798.15,
        oil_inlet_k: 494.0,
        contact: RiserContact::Seconds(3.0),
        air_inlet_k: 423.15,
        steam_inlet_k: 473.15,
        cat_cooler_kw: 0.0,
        s_to_coke_frac: 0.15,
        n_to_coke_frac: 0.35,
        product_pressure_pa: PRESSURE_PA,
        flue_pressure_pa: PRESSURE_PA,
        heat_duty_j: [-100_000_000, 100_000_000],
        caloric_correction_limit_w: 100_000_000,
    }
}

fn kernel(m: &Materials, model: FccL1Card, op: FccOperation) -> FccKernel<'_> {
    FccKernel::new(
        &m.layout,
        m.energy_card("card:fcc:l1:network-test@0.1.0"),
        model,
        &m.weights,
        &m.caloric,
        species(),
        op,
    )
    .unwrap()
}

fn inputs(m: &Materials) -> Vec<ProcessStream> {
    vec![
        m.inlet(m.feed(), 494.0),
        m.inlet(m.air(NOMINAL_OXYGEN_UMOL, NOMINAL_NITROGEN_UMOL), 423.15),
        m.inlet(m.steam(), 473.15),
    ]
}

fn materials_without_formation_terms() -> Materials {
    use caloric::{CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage};
    let mut m = Materials::new();
    let reference = EnthalpyReferenceId(Digest32::of(
        "fcc.thermal.fixture",
        b"zero-formation-counterexample",
    ));
    m.caloric = CaloricPackage::new(
        &m.layout,
        reference,
        CALORIC
            .into_iter()
            .map(|(component, _, cp)| {
                (
                    component,
                    CaloricCard::new(
                        reference,
                        CaloricCoefficients {
                            reference_temperature_k: 300.0,
                            liquid_reference_j_per_kg: 0.0,
                            vaporization_at_reference_j_per_kg: 0.0,
                            liquid_cp_j_per_kg_k: cp,
                            vapor_cp_j_per_kg_k: cp,
                        },
                        CaloricDomain {
                            minimum_temperature_k: 250.0,
                            maximum_temperature_k: 1_200.0,
                            minimum_pressure_pa: 100_000.0,
                            maximum_pressure_pa: 500_000.0,
                        },
                    )
                    .unwrap(),
                )
            })
            .collect(),
        std::collections::BTreeMap::new(),
    )
    .unwrap();
    m.reference = reference;
    m
}

fn run(
    m: &Materials,
    k: &FccKernel<'_>,
    inputs: &[ProcessStream],
) -> Result<forl_unitops::fcc::network::FccKernelRun, FccKernelError> {
    k.evaluate_interval_with_report(
        SimTimeNs(0),
        SimTimeNs(1_000_000_000),
        &m.layout,
        inputs,
        &[],
    )
}

fn audit(
    m: &Materials,
    k: &FccKernel<'_>,
    inputs: &[ProcessStream],
    out: &KernelOutput,
) -> Result<UnitStepReceipt, UnitStepError> {
    let in_material: Vec<_> = inputs.iter().map(|s| s.inventory.clone()).collect();
    let out_material: Vec<_> = out.outlets.iter().map(|s| s.inventory.clone()).collect();
    let in_energy: Vec<&dyn FlowEnthalpyPort> =
        inputs.iter().map(|s| s as &dyn FlowEnthalpyPort).collect();
    let out_energy: Vec<&dyn FlowEnthalpyPort> = out
        .outlets
        .iter()
        .map(|s| s as &dyn FlowEnthalpyPort)
        .collect();
    audit_unit_step(UnitStep {
        key: &ScheduledStep {
            unit: UnitId::parse("FCC-TEST/FCC-1").unwrap(),
            step: SimTimeNs(0),
        },
        rung: k.spec().rung,
        card: &k.spec().card,
        layout: &m.layout,
        weights: &m.weights,
        materials: StepMaterials {
            inflows: &in_material,
            outflows: &out_material,
            ..StepMaterials::default()
        },
        model: k.molecular_model(out),
        energy: EnergyStep {
            inlets: &in_energy,
            outlets: &out_energy,
            heat_into_unit_j: out.heat_into_unit_j,
            shaft_work_by_unit_j: out.shaft_work_by_unit_j,
            ..EnergyStep::default()
        },
    })
}

#[test]
fn actual_air_steam_and_a_distinct_product_pool_close_independently() {
    let m = Materials::new();
    let k = kernel(&m, FccL1Card::default(), operation());
    let feed = inputs(&m);
    let r = run(&m, &k, &feed).unwrap();
    assert_eq!(r.model.feed_mass_fg, 39_999_594_846_000_000_000);
    assert_eq!(
        r.steam_mass_fg,
        i128::from(STEAM_UMOL) * 1_000 * (2 * 1_008_000 + 15_999_000)
    );
    assert_eq!(r.steam_kg_s, r.steam_mass_fg as f64 / 1e18);
    assert_eq!(r.consumed_oxygen_umol, r.model.flue_gas.air_o2_in);
    assert!(r.consumed_oxygen_umol < r.supplied_oxygen_umol);
    let products = &r.output.outlets[0].inventory;
    let flue = &r.output.outlets[1].inventory;
    let unused = &r.output.outlets[2].inventory;
    assert!(!products.rows().contains_key(&OIL));
    assert!(!flue.rows().contains_key(&OIL));
    let p = r.model.hydrocarbon_products;
    assert_eq!(
        products.rows().get(&HYDROCARBONS),
        Some(&MaterialAmount::Attributed {
            bulk_umol: [p.c as i64, p.h as i64, p.s as i64, p.n as i64, 0, 0, 0],
            ash_ug: 0,
        })
    );
    assert_eq!(species_nmol(products, H2O), i128::from(STEAM_UMOL) * 1_000);
    for (ix, amount) in [
        (CO2, r.model.flue_gas.co2),
        (CO, r.model.flue_gas.co),
        (H2O, r.model.flue_gas.h2o),
        (SO2, r.model.flue_gas.so2),
        (O2, r.model.flue_gas.o2_excess),
    ] {
        assert_eq!(species_nmol(flue, ix), amount * 1_000);
    }
    assert_eq!(
        species_nmol(unused, O2),
        1_000 * (i128::from(NOMINAL_OXYGEN_UMOL) - r.consumed_oxygen_umol)
    );
    assert_eq!(
        species_nmol(flue, N2) + species_nmol(unused, N2),
        i128::from(NOMINAL_NITROGEN_UMOL) * 1_000 + r.model.flue_gas.n2_from_coke * 1_000
    );
    assert!(!r.output.apportionment_receipts.is_empty());
    assert_eq!(r.output.reaction_extents.len(), 9);
    assert!(r.output.closing_holdup.is_empty() && r.output.sinks.is_empty());
    r.utilities.check(&r.output).unwrap();
    assert_eq!(
        audit(&m, &k, &feed, &r.output).unwrap().energy().residual_j,
        0
    );
    // Independently remove the inert air. An unchanged scalar heat/coke solve
    // cannot conceal this real material loss from the native audit.
    let mut lost_nitrogen = r.output.clone();
    lost_nitrogen.outlets[1].inventory = StreamInventory::new(
        &m.layout,
        flue.rows()
            .iter()
            .filter(|(ix, _)| **ix != N2)
            .map(|(&ix, &row)| (ix, row)),
        [],
    )
    .unwrap();
    assert!(audit(&m, &k, &feed, &lost_nitrogen).is_err());
    let mut free_heat = r.output.clone();
    free_heat.heat_into_unit_j += 1;
    assert!(matches!(
        audit(&m, &k, &feed, &free_heat),
        Err(UnitStepError::Energy(_))
    ));
    assert_eq!(run(&m, &k, &feed).unwrap().output, r.output);
}

#[test]
fn finite_air_refuses_without_inventing_oxygen_or_consuming_inputs() {
    let m = Materials::new();
    let k = kernel(&m, FccL1Card::default(), operation());
    let mut feed = inputs(&m);
    feed[1] = m.inlet(m.air(4_000_000, 15_040_000), 423.15);
    let before = feed.clone();
    let error = run(&m, &k, &feed).unwrap_err();
    assert!(matches!(error, FccKernelError::OxygenShortage {
        required_umol, available_umol: 4_000_000,
    } if required_umol > 4_000_000));
    assert_eq!(error.refusal_code(), Some(111));
    assert_eq!(feed, before);
    feed[1] = m.inlet(m.air(0, 0), 423.15);
    assert_eq!(run(&m, &k, &feed).unwrap_err(), FccKernelError::NoOxygen);
    let ample = inputs(&m);
    let retry = run(&m, &k, &ample).unwrap();
    assert_eq!(
        audit(&m, &k, &ample, &retry.output)
            .unwrap()
            .energy()
            .residual_j,
        0
    );
}

#[test]
fn every_caloric_discrepancy_is_bounded_and_charged_as_actual_utility() {
    let m = Materials::new();
    let feed = inputs(&m);
    let k = kernel(&m, FccL1Card::default(), operation());
    let r = run(&m, &k, &feed).unwrap();
    assert_eq!(r.model_cooling_j, 1_500_000);
    assert_ne!(r.caloric_correction_j, 0);
    assert_eq!(
        r.caloric_correction_j,
        i128::from(r.output.heat_into_unit_j) + i128::from(r.model_cooling_j)
    );
    assert_eq!(r.caloric_correction_limit_j, 100_000_000);
    let mut strict = operation();
    strict.caloric_correction_limit_w = 0;
    let strict = kernel(&m, FccL1Card::default(), strict);
    assert_eq!(
        run(&m, &strict, &feed).unwrap_err(),
        FccKernelError::CaloricCorrectionLimit {
            correction_j: r.caloric_correction_j,
            maximum_abs_j: 0,
        }
    );
    let mut op = operation();
    op.caloric_correction_limit_w = r.caloric_correction_j.unsigned_abs() as u64;
    let exact = kernel(&m, FccL1Card::default(), op);
    assert_eq!(
        run(&m, &exact, &feed).unwrap().output.outlets,
        r.output.outlets
    );
    op.caloric_correction_limit_w -= 1;
    assert!(matches!(
        run(&m, &kernel(&m, FccL1Card::default(), op), &feed),
        Err(FccKernelError::CaloricCorrectionLimit { .. })
    ));
    let detailed = k
        .evaluate_interval_with_utilities(
            SimTimeNs(0),
            SimTimeNs(1_000_000_000),
            &m.layout,
            &feed,
            &[],
        )
        .unwrap();
    assert_eq!(detailed.output, r.output);
    assert_eq!(detailed.utilities, r.utilities);
}

#[test]
fn actual_inlet_temperatures_and_reference_cannot_be_silently_replaced() {
    let m = Materials::new();
    let k = kernel(&m, FccL1Card::default(), operation());
    for inlet in [1, 2] {
        let mut feed = inputs(&m);
        feed[inlet].enthalpy = feed[inlet].enthalpy.add_heat(1).unwrap();
        let error = run(&m, &k, &feed).unwrap_err();
        assert!(
            matches!(error, FccKernelError::InletEnthalpyMismatch { inlet: actual, .. } if actual == inlet)
        );
        assert_eq!(error.refusal_code(), Some(103));
    }
    let mut feed = inputs(&m);
    let foreign = EnthalpyReferenceId(Digest32::of("fcc-test-reference", b"foreign"));
    feed[0].enthalpy = TotalEnthalpy::compose(
        FormationEnthalpy::on_reference(foreign, 0),
        SensibleEnthalpy::on_reference(foreign, 1),
        ResidualEnthalpy::on_reference(foreign, 0),
        foreign,
    )
    .unwrap();
    assert_eq!(run(&m, &k, &feed).unwrap_err().refusal_code(), Some(924));
}

#[test]
fn the_same_rates_over_two_seconds_preserve_the_operating_point() {
    let m = Materials::new();
    let mut op = operation();
    op.heat_duty_j = [-300_000_000, 300_000_000];
    let k = kernel(&m, FccL1Card::default(), op);
    let feed = inputs(&m);
    let a = run(&m, &k, &feed).unwrap();
    let doubled: Vec<_> = feed
        .iter()
        .zip([494.0, 423.15, 473.15])
        .map(|(flow, temperature)| {
            m.inlet(
                StreamInventory::mix(&m.layout, &[flow.inventory.clone(), flow.inventory.clone()])
                    .unwrap(),
                temperature,
            )
        })
        .collect();
    let b = k
        .evaluate_interval_with_report(
            SimTimeNs(-1_000_000_000),
            SimTimeNs(1_000_000_000),
            &m.layout,
            &doubled,
            &[],
        )
        .unwrap();
    assert_eq!(b.model.feed_mass_fg, 2 * a.model.feed_mass_fg);
    assert_eq!(b.model.oil_feed_kg_s, a.model.oil_feed_kg_s);
    assert_eq!(b.steam_kg_s, a.steam_kg_s);
    assert_eq!(b.air_oxygen_mass_fraction, a.air_oxygen_mass_fraction);
    assert_eq!(
        b.caloric_correction_limit_j,
        2 * a.caloric_correction_limit_j
    );
    assert_eq!(b.model_cooling_j, 2 * a.model_cooling_j);
    let blower = FccL1Card::default().air_blower_max_kg_s;
    let expected = [
        ("heat-duty", a.output.heat_into_unit_j as f64, [-3e8, 3e8]),
        (
            "caloric-correction",
            a.caloric_correction_j.abs() as f64,
            [0.0, a.caloric_correction_limit_j as f64],
        ),
        ("air-blower", a.actual_air_kg_s, [0.0, blower]),
    ];
    let told = a.output.limits.iter();
    let told: Vec<_> = told
        .map(|one| (one.name, one.value(), one.supported()))
        .collect();
    assert_eq!(told, expected);
    for (one, two) in [
        (a.model.regen_temp_k, b.model.regen_temp_k),
        (a.model.yields.coke, b.model.yields.coke),
        (a.actual_air_kg_s, b.actual_air_kg_s),
    ] {
        assert!(
            (one - two).abs() <= FccL1Card::default().heat_balance_tol_rel * one.abs().max(1.0)
        );
    }
    assert_eq!(
        audit(&m, &k, &doubled, &b.output)
            .unwrap()
            .energy()
            .residual_j,
        0
    );
    assert_eq!(
        k.evaluate(&m.layout, &feed, &[]).unwrap_err(),
        FccKernelError::MissingInterval
    );
    assert_eq!(
        k.evaluate_interval(SimTimeNs(1), SimTimeNs(1), &m.layout, &feed, &[])
            .unwrap_err(),
        FccKernelError::InvalidInterval
    );
}

#[test]
fn air_composition_is_derived_and_model_operation_and_calorics_are_bound() {
    let m = Materials::new();
    let k = kernel(&m, FccL1Card::default(), operation());
    let feed = inputs(&m);
    let base = run(&m, &k, &feed).unwrap();
    let oxygen_mass = i128::from(NOMINAL_OXYGEN_UMOL) * 1_000 * 2 * 15_999_000;
    let nitrogen_mass = i128::from(NOMINAL_NITROGEN_UMOL) * 1_000 * 2 * 14_007_000;
    assert_eq!(
        base.air_oxygen_mass_fraction,
        oxygen_mass as f64 / (oxygen_mass + nitrogen_mass) as f64
    );
    let changed = kernel(
        &m,
        FccL1Card {
            air_oxygen_mass_frac: 0.5,
            ..FccL1Card::default()
        },
        operation(),
    );
    assert_eq!(
        k.spec(),
        changed.spec(),
        "the superseded independent oxygen fraction is inert"
    );
    assert_eq!(base.output, run(&m, &changed, &feed).unwrap().output);
    let mut diluted = feed.clone();
    diluted[1] = m.inlet(
        m.air(NOMINAL_OXYGEN_UMOL, NOMINAL_NITROGEN_UMOL + 1_504_000),
        423.15,
    );
    let diluted = run(&m, &k, &diluted).unwrap();
    assert!(diluted.air_oxygen_mass_fraction < base.air_oxygen_mass_fraction);
    assert_ne!(diluted.model.regen_temp_k, base.model.regen_temp_k);
    let altered_model = FccL1Card {
        oil_vaporization_kj_kg: 191.0,
        ..FccL1Card::default()
    };
    assert_ne!(
        k.spec().card.unit_card(),
        kernel(&m, altered_model, operation())
            .spec()
            .card
            .unit_card()
    );
    let mut altered_operation = operation();
    altered_operation.caloric_correction_limit_w -= 1;
    assert_ne!(
        k.spec().card.unit_card(),
        kernel(&m, FccL1Card::default(), altered_operation)
            .spec()
            .card
            .unit_card()
    );
}

#[test]
fn supplemental_heating_does_not_cancel_the_declared_cooling_service() {
    let m = materials_without_formation_terms();
    let k = kernel(&m, FccL1Card::default(), operation());
    let feed = inputs(&m);
    let r = run(&m, &k, &feed).unwrap();
    assert!(r.caloric_correction_j > 0);
    assert!(r.utilities.heating_j > 0 && r.utilities.cooling_j > 0);
    assert_eq!(r.utilities.cooling_j, 1_500_000);
    assert_eq!(
        i128::from(r.utilities.heating_j) - i128::from(r.utilities.cooling_j),
        i128::from(r.output.heat_into_unit_j)
    );
    r.utilities.check(&r.output).unwrap();
    assert_eq!(
        audit(&m, &k, &feed, &r.output).unwrap().energy().residual_j,
        0
    );
}

#[test]
fn signed_inert_and_steam_carries_survive_but_fractional_oxidant_is_explicitly_excluded() {
    let m = Materials::new();
    let k = kernel(&m, FccL1Card::default(), operation());
    let mut feed = inputs(&m);
    let air = StreamInventory::new(
        &m.layout,
        [
            (
                O2,
                MaterialAmount::Species {
                    umol: NOMINAL_OXYGEN_UMOL,
                    carry_nmol: 0,
                },
            ),
            (
                N2,
                MaterialAmount::Species {
                    umol: NOMINAL_NITROGEN_UMOL,
                    carry_nmol: -11,
                },
            ),
        ],
        [],
    )
    .unwrap();
    feed[1] = m.inlet(air, 423.15);
    feed[2] = m.inlet(
        StreamInventory::new(
            &m.layout,
            [(
                H2O,
                MaterialAmount::Species {
                    umol: STEAM_UMOL,
                    carry_nmol: -7,
                },
            )],
            [],
        )
        .unwrap(),
        473.15,
    );
    let r = run(&m, &k, &feed).unwrap();
    assert_eq!(
        species_nmol(&r.output.outlets[0].inventory, H2O),
        i128::from(STEAM_UMOL) * 1_000 - 7
    );
    assert_eq!(
        species_nmol(&r.output.outlets[1].inventory, N2)
            + species_nmol(&r.output.outlets[2].inventory, N2),
        i128::from(NOMINAL_NITROGEN_UMOL) * 1_000 - 11 + r.model.flue_gas.n2_from_coke * 1_000
    );
    assert_eq!(
        audit(&m, &k, &feed, &r.output).unwrap().energy().residual_j,
        0
    );
    feed[1] = m.inlet(
        StreamInventory::new(
            &m.layout,
            [
                (
                    O2,
                    MaterialAmount::Species {
                        umol: NOMINAL_OXYGEN_UMOL,
                        carry_nmol: 1,
                    },
                ),
                (
                    N2,
                    MaterialAmount::Species {
                        umol: NOMINAL_NITROGEN_UMOL,
                        carry_nmol: 0,
                    },
                ),
            ],
            [],
        )
        .unwrap(),
        423.15,
    );
    assert_eq!(
        run(&m, &k, &feed).unwrap_err(),
        FccKernelError::FractionalOxygen
    );
}

#[test]
fn unsupported_feed_accounts_and_inlet_bindings_cannot_disappear() {
    let m = Materials::new();
    let k = kernel(&m, FccL1Card::default(), operation());
    for column in 4..8 {
        let mut feed = inputs(&m);
        let mut bulk = [
            2_864_000_000,
            4_762_000_000,
            18_715_000,
            14_278_000,
            0,
            0,
            0,
        ];
        if column < 7 {
            bulk[column] = 1;
        }
        feed[0].inventory = StreamInventory::new(
            &m.layout,
            [(
                OIL,
                MaterialAmount::Attributed {
                    bulk_umol: bulk,
                    ash_ug: i64::from(column == 7),
                },
            )],
            [],
        )
        .unwrap();
        assert_eq!(
            run(&m, &k, &feed).unwrap_err(),
            FccKernelError::UnsupportedFeedAccounts
        );
    }
    // Organic chlorine is carried only by a pseudocomponent, so the feed itself is refused before the kernel runs.
    assert!(matches!(
        StreamInventory::new(
            &m.layout,
            m.feed().rows().iter().map(|(&ix, &row)| (ix, row)),
            [(TraceAccount::OrganicChlorine(OIL), 1)]
        ),
        Err(forl_stream::InventoryError::InvalidTrace(
            TraceAccount::OrganicChlorine(OIL)
        ))
    ));
    let mut feed = inputs(&m);
    feed[0].inventory = StreamInventory::new(
        &m.layout,
        m.feed().rows().iter().map(|(&ix, &row)| (ix, row)),
        [(TraceAccount::Mercury, 1)],
    )
    .unwrap();
    assert_eq!(
        run(&m, &k, &feed).unwrap_err(),
        FccKernelError::TraceInventory(0)
    );
    let mut bindings = species();
    bindings.hydrocarbon_products = OIL;
    assert!(matches!(
        FccKernel::new(
            &m.layout,
            m.energy_card("card:fcc:l1:network-test@0.1.0"),
            FccL1Card::default(),
            &m.weights,
            &m.caloric,
            bindings,
            operation()
        ),
        Err(FccKernelError::DuplicateBinding(OIL))
    ));
}

#[test]
fn both_burn_modes_use_actual_native_flue_species() {
    let m = Materials::new();
    let feed = inputs(&m);
    let full = kernel(&m, FccL1Card::default(), operation());
    let partial = kernel(
        &m,
        FccL1Card {
            mode: RegeneratorMode::PartialBurn {
                co_to_co2_ratio: 0.25,
            },
            ..FccL1Card::default()
        },
        operation(),
    );
    let a = run(&m, &full, &feed).unwrap();
    let b = run(&m, &partial, &feed).unwrap();
    assert!(
        species_nmol(&b.output.outlets[1].inventory, CO)
            > 20 * species_nmol(&a.output.outlets[1].inventory, CO)
    );
    assert!(b.model.regen_temp_k < a.model.regen_temp_k);
    assert_eq!(species_nmol(&b.output.outlets[1].inventory, O2), 0);
    assert_eq!(
        audit(&m, &partial, &feed, &b.output)
            .unwrap()
            .energy()
            .residual_j,
        0
    );
}

#[test]
fn interval_subdivision_cannot_erase_a_positive_mandatory_cooling_service() {
    let m = materials_without_formation_terms();
    // One watt over each 0.4 s interval is less than one joule, but positive.
    // A nearest-joule policy erases all five cooling services while retaining
    // two joules for the same charge evaluated over one two-second interval.
    // These calorics require simultaneous heating, so losing mandatory cooling
    // cannot be masked by a larger cooling correction in the gross demand.
    let model = FccL1Card {
        regen_heat_loss_kw: 0.001,
        air_blower_max_kg_s: 1_000.0,
        t_rg_min_k: 848.15,
        t_rg_max_k: 1_200.0,
        max_cat_to_oil: 100.0,
        ..FccL1Card::default()
    };
    let mut op = operation();
    op.heat_duty_j = [-1_000_000_000, 1_000_000_000];
    op.caloric_correction_limit_w = 1_000_000_000;
    let k = kernel(&m, model, op);
    let feed = inputs(&m);
    let mut mandatory = 0;
    for part in 0..5 {
        let r = k
            .evaluate_interval_with_report(
                SimTimeNs(part * 400_000_000),
                SimTimeNs((part + 1) * 400_000_000),
                &m.layout,
                &feed,
                &[],
            )
            .unwrap();
        assert_eq!(r.model_cooling_j, 1);
        assert!(r.model_cooling_roundoff_j < 0.0 && r.model_cooling_roundoff_j > -1.0);
        assert!(r.caloric_correction_j > 0);
        assert_eq!(r.utilities.cooling_j, r.model_cooling_j);
        r.utilities.check(&r.output).unwrap();
        assert_eq!(
            audit(&m, &k, &feed, &r.output).unwrap().energy().residual_j,
            0
        );
        mandatory += r.utilities.cooling_j;
    }
    let aggregate: Vec<_> = feed
        .iter()
        .zip([494.0, 423.15, 473.15])
        .map(|(flow, temperature)| {
            m.inlet(
                StreamInventory::mix(&m.layout, &vec![flow.inventory.clone(); 5]).unwrap(),
                temperature,
            )
        })
        .collect();
    let whole = k
        .evaluate_interval_with_report(
            SimTimeNs(0),
            SimTimeNs(2_000_000_000),
            &m.layout,
            &aggregate,
            &[],
        )
        .unwrap();
    assert_eq!(whole.model_cooling_j, 2);
    assert_eq!(whole.utilities.cooling_j, whole.model_cooling_j);
    assert!(mandatory >= whole.utilities.cooling_j);
    assert_eq!(
        audit(&m, &k, &aggregate, &whole.output)
            .unwrap()
            .energy()
            .residual_j,
        0
    );
}
