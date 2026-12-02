//! Independent synthetic equilibrium and exact reaction-accounting fixtures.
//! Constants are chosen so the plan's FX-EDR-20 products are an analytic
//! equilibrium. They are not calibrated methane-reformer property data.
use forl_balance::ReactionExtent;
use forl_balance::closure::StepMaterials;
use forl_balance::molecular_balance::{MolecularModel, audit_molecular_step};
use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory,
    TraceAccount,
};
use forl_types::{
    DependencyRef, Digest32, HostScope, ReferenceKind, SimTimeNs, SpeciesToken, UnitCardId,
    UnitCardRef, UnitId,
};
use forl_unitops::smr::*;

const CH4: ComponentIx = ComponentIx(4);
const WATER: ComponentIx = ComponentIx(1);
const CO: ComponentIx = ComponentIx(7);
const CO2: ComponentIx = ComponentIx(2);
const H2: ComponentIx = ComponentIx(0);
const N2: ComponentIx = ComponentIx(9);

fn source() -> UnitCardRef {
    UnitCardRef {
        id: UnitCardId::parse("card:smr:l1:synthetic-equilibrium@0.1.0").unwrap(),
        digest: Digest32::of("smr-source", b"synthetic"),
    }
}

fn layout() -> ComponentLayout {
    let molecule = |name, atoms: &[(u8, u16)]| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        atoms: atoms.into(),
        standard_state: ReferenceKind::parse("fixture").unwrap(),
    };
    ComponentLayout::new(
        DependencyRef {
            kind: ReferenceKind::parse("synthetic").unwrap(),
            digest: Digest32::of("smr-layout", b"sparse-order"),
        },
        vec![
            (H2, molecule("H2", &[(1, 2)])),
            (WATER, molecule("H2O", &[(1, 2), (8, 1)])),
            (CO2, molecule("CO2", &[(6, 1), (8, 2)])),
            (CH4, molecule("CH4", &[(1, 4), (6, 1)])),
            (CO, molecule("CO", &[(6, 1), (8, 1)])),
            (N2, molecule("N2", &[(7, 2)])),
        ],
    )
    .unwrap()
}

fn species() -> SmrSpecies {
    SmrSpecies {
        methane: CH4,
        water: WATER,
        carbon_monoxide: CO,
        carbon_dioxide: CO2,
        hydrogen: H2,
    }
}

fn constants() -> [LogEquilibriumConstant; 2] {
    [
        LogEquilibriumConstant {
            reference_temperature_k: 1100.0,
            log_k_at_reference: (16000.0_f64 / 81.0).ln(),
            inverse_temperature_coefficient_k: 20_000.0,
        },
        LogEquilibriumConstant {
            reference_temperature_k: 1100.0,
            log_k_at_reference: 0.9_f64.ln(),
            inverse_temperature_coefficient_k: -5_000.0,
        },
    ]
}

fn domain() -> SmrDomain {
    SmrDomain {
        temperature_k: [800.0, 1300.0],
        pressure_pa: [100_000.0, 5_000_000.0],
        approach_temperature_k: [0.0, 50.0],
        steam_to_carbon: [0.0, 10.0],
    }
}

fn settings() -> SmrSolve {
    SmrSolve {
        max_evaluations: 8192,
        log_equilibrium_tolerance: 1e-10,
        max_quantized_log_residual: 1e-4,
    }
}

fn card(layout: &ComponentLayout) -> SmrCard {
    SmrCard::new(
        source(),
        layout,
        species(),
        [N2],
        constants(),
        100_000.0,
        domain(),
        settings(),
    )
    .unwrap()
}

fn conditions() -> SmrConditions {
    SmrConditions {
        temperature_k: 1100.0,
        pressure_pa: 2_500_000.0,
        approach_temperature_k: 0.0,
    }
}

fn feed(layout: &ComponentLayout, amounts: [(ComponentIx, i64); 2]) -> StreamInventory {
    StreamInventory::new(
        layout,
        amounts.map(|(ix, umol)| {
            (
                ix,
                MaterialAmount::Species {
                    umol,
                    carry_nmol: 0,
                },
            )
        }),
        [],
    )
    .unwrap()
}

fn known_feed(layout: &ComponentLayout) -> StreamInventory {
    feed(layout, [(CH4, 1_000_000), (WATER, 3_000_000)])
}

fn nmol(material: &StreamInventory, ix: ComponentIx) -> i128 {
    match material.rows().get(&ix) {
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            i128::from(*umol) * 1000 + i128::from(*carry_nmol)
        }
        None => 0,
        _ => panic!("molecular fixture"),
    }
}

fn assert_closed(
    layout: &ComponentLayout,
    card: &SmrCard,
    inlet: &StreamInventory,
    run: &SmrProducts,
) {
    assert_eq!(
        inlet.elements(layout).unwrap(),
        run.effluent.elements(layout).unwrap()
    );
    let weights = AtomicWeights::new(
        Digest32::of("smr-weights", b"integer"),
        &[
            (1, 1_000_000),
            (6, 12_000_000),
            (7, 14_000_000),
            (8, 16_000_000),
        ],
    )
    .unwrap();
    audit_molecular_step(
        &UnitId::parse("SMR-TEST/REACTOR-1").unwrap(),
        SimTimeNs(0),
        card.reactions().card(),
        layout,
        &weights,
        &StepMaterials {
            inflows: std::slice::from_ref(inlet),
            outflows: std::slice::from_ref(&run.effluent),
            ..Default::default()
        },
        MolecularModel::Reactions {
            matrix: card.reactions(),
            extents: &run.extents,
        },
    )
    .unwrap();
}

#[test]
fn fx_edr_20_shared_columns_have_exact_known_products() {
    let layout = layout();
    let card = card(&layout);
    let inlet = known_feed(&layout);
    let result = card
        .reactions()
        .apply_to_stream(
            &layout,
            &inlet,
            &[(0, ReactionExtent(700_000)), (1, ReactionExtent(300_000))],
        )
        .unwrap();
    for (ix, expected) in [
        (CH4, 300_000),
        (WATER, 2_000_000),
        (CO, 400_000),
        (CO2, 300_000),
        (H2, 2_400_000),
    ] {
        assert_eq!(nmol(&result, ix), i128::from(expected) * 1000);
    }
    assert_eq!(
        inlet.elements(&layout).unwrap(),
        result.elements(&layout).unwrap()
    );
}

#[test]
fn independently_inverted_equilibrium_recovers_fx_edr_20() {
    let layout = layout();
    let card = card(&layout);
    let inlet = known_feed(&layout);
    let run = card.run(&layout, &inlet, conditions()).unwrap();
    assert_eq!(
        run.extents,
        [(0, ReactionExtent(700_000)), (1, ReactionExtent(300_000))]
    );
    assert!(
        run.equilibrium
            .continuous_log_residual
            .unwrap()
            .iter()
            .all(|r| r.abs() <= 1e-10)
    );
    assert!(
        run.equilibrium
            .quantized_log_residual
            .unwrap()
            .iter()
            .all(|r| r.abs() <= 1e-10)
    );
    assert_eq!(run.equilibrium.generation_scope, HostScope::OneHost);
    assert!(run.equilibrium.evaluations <= settings().max_evaluations);
    assert_closed(&layout, &card, &inlet, &run);
    let repeat = card.run(&layout, &inlet, conditions()).unwrap();
    assert_eq!(run.extents, repeat.extents);
    assert_eq!(run.effluent, repeat.effluent);
    assert_eq!(run.equilibrium, repeat.equilibrium);
}

#[test]
fn throughput_scales_the_same_equilibrium_without_hidden_hydrogen() {
    let layout = layout();
    let card = card(&layout);
    for scale in [250_000, 500_000, 1_000_000, 2_000_000] {
        let inlet = feed(&layout, [(CH4, scale), (WATER, 3 * scale)]);
        let run = card.run(&layout, &inlet, conditions()).unwrap();
        assert_eq!(run.extents[0].1.0, scale * 7 / 10);
        assert_eq!(run.extents[1].1.0, scale * 3 / 10);
        assert_eq!(nmol(&run.effluent, H2), i128::from(scale) * 2400);
        assert_closed(&layout, &card, &inlet, &run);
    }
}

#[test]
fn reverse_reforming_and_shift_use_signed_coupled_extents() {
    let layout = layout();
    let card = card(&layout);
    // Adding 100,000 of each forward reaction to the known equilibrium
    // products makes a feed whose equilibrium extents are both -100,000.
    let inlet = StreamInventory::new(
        &layout,
        [
            (CH4, 200_000),
            (WATER, 1_800_000),
            (CO, 400_000),
            (CO2, 400_000),
            (H2, 2_800_000),
        ]
        .map(|(ix, umol)| {
            (
                ix,
                MaterialAmount::Species {
                    umol,
                    carry_nmol: 0,
                },
            )
        }),
        [],
    )
    .unwrap();
    let run = card.run(&layout, &inlet, conditions()).unwrap();
    assert_eq!(
        run.extents,
        [(0, ReactionExtent(-100_000)), (1, ReactionExtent(-100_000))]
    );
    assert_eq!(nmol(&run.effluent, H2), 2_400_000_000);
    assert_closed(&layout, &card, &inlet, &run);
}

#[test]
fn pressure_inert_dilution_and_approach_change_conversion() {
    let layout = layout();
    let card = card(&layout);
    let inlet = known_feed(&layout);
    let base = card.run(&layout, &inlet, conditions()).unwrap();
    let lower_pressure = card
        .run(
            &layout,
            &inlet,
            SmrConditions {
                pressure_pa: 1_250_000.0,
                ..conditions()
            },
        )
        .unwrap();
    assert!(lower_pressure.extents[0].1.0 > base.extents[0].1.0);
    let inert = feed(&layout, [(N2, 4_000_000), (CH4, 0)]);
    let diluted = StreamInventory::mix(&layout, &[inlet.clone(), inert]).unwrap();
    let with_inert = card.run(&layout, &diluted, conditions()).unwrap();
    assert!(with_inert.extents[0].1.0 > base.extents[0].1.0);
    assert_eq!(nmol(&with_inert.effluent, N2), 4_000_000_000);
    let approach = card
        .run(
            &layout,
            &inlet,
            SmrConditions {
                approach_temperature_k: 25.0,
                ..conditions()
            },
        )
        .unwrap();
    assert_eq!(approach.equilibrium.equilibrium_temperature_k, 1075.0);
    assert!(approach.extents[0].1.0 < base.extents[0].1.0);
    let hotter = card
        .run(
            &layout,
            &inlet,
            SmrConditions {
                temperature_k: 1200.0,
                ..conditions()
            },
        )
        .unwrap();
    assert!(hotter.extents[0].1.0 > base.extents[0].1.0);
    assert_closed(&layout, &card, &diluted, &with_inert);
    assert_closed(&layout, &card, &inlet, &approach);
}

#[test]
fn reference_pressure_is_part_of_the_dimensionless_equilibrium_convention() {
    let layout = layout();
    let first = card(&layout)
        .run(&layout, &known_feed(&layout), conditions())
        .unwrap();
    let mut changed = constants();
    changed[0].log_k_at_reference -= 2.0 * 2.0_f64.ln();
    let changed = SmrCard::new(
        source(),
        &layout,
        species(),
        [N2],
        changed,
        200_000.0,
        domain(),
        settings(),
    )
    .unwrap();
    let second = changed
        .run(&layout, &known_feed(&layout), conditions())
        .unwrap();
    assert_eq!(first.effluent, second.effluent);
}

#[test]
fn signed_carries_participate_in_equilibrium_and_survive_exact_reactions() {
    let layout = layout();
    let card = card(&layout);
    let inlet = StreamInventory::new(
        &layout,
        [
            (
                CH4,
                MaterialAmount::Species {
                    umol: 1_000_000,
                    carry_nmol: -999,
                },
            ),
            (
                WATER,
                MaterialAmount::Species {
                    umol: 3_000_000,
                    carry_nmol: 333,
                },
            ),
            (
                N2,
                MaterialAmount::Species {
                    umol: 100_000,
                    carry_nmol: -17,
                },
            ),
        ],
        [],
    )
    .unwrap();
    let run = card.run(&layout, &inlet, conditions()).unwrap();
    for ix in [CH4, WATER, N2] {
        let MaterialAmount::Species {
            carry_nmol: before, ..
        } = inlet.rows()[&ix]
        else {
            unreachable!()
        };
        let MaterialAmount::Species {
            carry_nmol: after, ..
        } = run.effluent.rows()[&ix]
        else {
            unreachable!()
        };
        assert_eq!(before, after);
    }
    assert_closed(&layout, &card, &inlet, &run);
    let n = [CH4, WATER, CO, CO2, H2].map(|ix| nmol(&run.effluent, ix) as f64);
    let total = n.into_iter().sum::<f64>() + nmol(&run.effluent, N2) as f64;
    let q_smr = (n[2] * n[4].powi(3) / (n[0] * n[1])) * (25.0 / total).powi(2);
    let q_wgs = n[3] * n[4] / (n[2] * n[1]);
    assert!((q_smr.ln() - constants()[0].log_k_at_reference).abs() <= 1e-4);
    assert!((q_wgs.ln() - constants()[1].log_k_at_reference).abs() <= 1e-4);
}

#[test]
fn empty_inert_and_chemically_frozen_feeds_have_no_fake_equilibrium_residual() {
    let layout = layout();
    let card = card(&layout);
    for inlet in [
        StreamInventory::new(&layout, [], []).unwrap(),
        feed(&layout, [(N2, 1000), (CH4, 0)]),
        feed(&layout, [(CH4, 1000), (WATER, 0)]),
        feed(&layout, [(WATER, 1000), (CO2, 1000)]),
    ] {
        let run = card.run(&layout, &inlet, conditions()).unwrap();
        assert_eq!(run.effluent, inlet);
        assert_eq!(
            run.extents,
            [(0, ReactionExtent(0)), (1, ReactionExtent(0))]
        );
        assert_eq!(run.equilibrium.evaluations, 0);
        assert_eq!(run.equilibrium.continuous_log_residual, None);
        assert_eq!(run.equilibrium.quantized_log_residual, None);
        assert_closed(&layout, &card, &inlet, &run);
    }
}

#[test]
fn bounded_work_domain_and_integer_grain_fail_explicitly() {
    let layout = layout();
    let budget = SmrCard::new(
        source(),
        &layout,
        species(),
        [N2],
        constants(),
        100_000.0,
        domain(),
        SmrSolve {
            max_evaluations: 1,
            ..settings()
        },
    )
    .unwrap();
    assert_eq!(
        budget
            .run(&layout, &known_feed(&layout), conditions())
            .unwrap_err(),
        SmrError::BudgetExceeded { evaluations: 1 }
    );
    let card = card(&layout);
    let error = card
        .run(
            &layout,
            &feed(&layout, [(CH4, 1), (WATER, 3)]),
            conditions(),
        )
        .unwrap_err();
    assert!(matches!(error, SmrError::QuantizationInfeasible));
    assert_eq!(error.refusal_code(), Some(106));
    let tight = SmrCard::new(
        source(),
        &layout,
        species(),
        [N2],
        constants(),
        100_000.0,
        domain(),
        SmrSolve {
            max_quantized_log_residual: 1e-12,
            ..settings()
        },
    )
    .unwrap();
    assert!(matches!(
        tight
            .run(
                &layout,
                &feed(&layout, [(CH4, 997), (WATER, 2991)]),
                conditions()
            )
            .unwrap_err(),
        SmrError::QuantizationTolerance { .. }
    ));
    for outside in [
        SmrConditions {
            temperature_k: 700.0,
            ..conditions()
        },
        SmrConditions {
            pressure_pa: f64::NAN,
            ..conditions()
        },
        SmrConditions {
            approach_temperature_k: 51.0,
            ..conditions()
        },
        SmrConditions {
            temperature_k: 800.0,
            approach_temperature_k: 1.0,
            ..conditions()
        },
    ] {
        assert_eq!(
            card.run(&layout, &known_feed(&layout), outside)
                .unwrap_err(),
            SmrError::OutsideDomain
        );
    }
    let wet_domain = SmrDomain {
        steam_to_carbon: [2.5, 3.5],
        ..domain()
    };
    let wet = SmrCard::new(
        source(),
        &layout,
        species(),
        [N2],
        constants(),
        100_000.0,
        wet_domain,
        settings(),
    )
    .unwrap();
    assert!(matches!(
        wet.run(
            &layout,
            &feed(&layout, [(CH4, 1000), (WATER, 0)]),
            conditions()
        )
        .unwrap_err(),
        SmrError::SteamCarbonOutsideDomain { .. }
    ));
}

#[test]
fn undeclared_stock_and_trace_contaminants_do_not_disappear() {
    let layout = layout();
    let no_inert = SmrCard::new(
        source(),
        &layout,
        species(),
        [],
        constants(),
        100_000.0,
        domain(),
        settings(),
    )
    .unwrap();
    let inlet = StreamInventory::mix(
        &layout,
        &[known_feed(&layout), feed(&layout, [(N2, 1), (CH4, 0)])],
    )
    .unwrap();
    assert_eq!(
        no_inert.run(&layout, &inlet, conditions()).unwrap_err(),
        SmrError::UnexpectedComponent(N2)
    );
    let inlet = StreamInventory::new(
        &layout,
        known_feed(&layout)
            .rows()
            .iter()
            .map(|(&ix, &amount)| (ix, amount)),
        [(TraceAccount::HydrogenChloride, 1)],
    )
    .unwrap();
    assert_eq!(
        card(&layout)
            .run(&layout, &inlet, conditions())
            .unwrap_err(),
        SmrError::TraceInventory
    );
    assert_eq!(
        SmrCard::new(
            source(),
            &layout,
            SmrSpecies {
                hydrogen: N2,
                ..species()
            },
            [],
            constants(),
            100_000.0,
            domain(),
            settings()
        )
        .unwrap_err(),
        SmrError::WrongSpecies(N2)
    );
}

#[test]
fn molecular_replay_rejects_a_planted_wrong_extent() {
    let layout = layout();
    let card = card(&layout);
    let inlet = known_feed(&layout);
    let run = card.run(&layout, &inlet, conditions()).unwrap();
    let weights = AtomicWeights::new(
        Digest32::of("smr-weights", b"integer"),
        &[(1, 1_000_000), (6, 12_000_000), (8, 16_000_000)],
    )
    .unwrap();
    assert!(
        audit_molecular_step(
            &UnitId::parse("SMR-TEST/REACTOR-1").unwrap(),
            SimTimeNs(0),
            card.reactions().card(),
            &layout,
            &weights,
            &StepMaterials {
                inflows: &[inlet],
                outflows: &[run.effluent],
                ..Default::default()
            },
            MolecularModel::Reactions {
                matrix: card.reactions(),
                extents: &[(0, ReactionExtent(699_999)), (1, ReactionExtent(300_000))]
            },
        )
        .is_err()
    );
}
