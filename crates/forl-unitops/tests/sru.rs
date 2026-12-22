//! Synthetic L1 stage laws verify exact sulfur accounting, not plant calibration.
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
use forl_unitops::sru::{
    ClausProducts, ClausStageCard, ClausStageLimit, ClausTrainCard, SruError, SruSpecies,
};

// Deliberately sparse and different from chemical-role order.
const SO2: ComponentIx = ComponentIx(1);
const CO2: ComponentIx = ComponentIx(2);
const N2: ComponentIx = ComponentIx(3);
const O2: ComponentIx = ComponentIx(4);
const WATER: ComponentIx = ComponentIx(6);
const NH3: ComponentIx = ComponentIx(8);
const H2S: ComponentIx = ComponentIx(12);
const S: ComponentIx = ComponentIx(19);
const COS: ComponentIx = ComponentIx(22);

fn source() -> UnitCardRef {
    UnitCardRef {
        id: UnitCardId::parse("card:sru:l1:synthetic-claus@0.1.0").unwrap(),
        digest: Digest32::of("claus-source", b"synthetic"),
    }
}

fn layout_with_sulfur(
    revision: &[u8],
    sulfur_name: &str,
    sulfur_atoms: &[(u8, u16)],
) -> ComponentLayout {
    let molecule = |name, atoms: &[(u8, u16)]| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        atoms: atoms.into(),
        standard_state: ReferenceKind::parse("fixture").unwrap(),
    };
    ComponentLayout::new(
        DependencyRef {
            kind: ReferenceKind::parse("synthetic").unwrap(),
            digest: Digest32::of("claus-layout", revision),
        },
        vec![
            (SO2, molecule("SO2", &[(8, 2), (16, 1)])),
            (CO2, molecule("CO2", &[(6, 1), (8, 2)])),
            (N2, molecule("N2", &[(7, 2)])),
            (O2, molecule("O2", &[(8, 2)])),
            (WATER, molecule("H2O", &[(1, 2), (8, 1)])),
            (NH3, molecule("NH3", &[(1, 3), (7, 1)])),
            (H2S, molecule("H2S", &[(1, 2), (16, 1)])),
            (S, molecule(sulfur_name, sulfur_atoms)),
            (COS, molecule("COS", &[(6, 1), (8, 1), (16, 1)])),
        ],
    )
    .unwrap()
}

fn layout() -> ComponentLayout {
    layout_with_sulfur(b"sparse", "S", &[(16, 1)])
}

fn species() -> SruSpecies {
    SruSpecies {
        hydrogen_sulfide: H2S,
        sulfur_dioxide: SO2,
        water: WATER,
        elemental_sulfur: S,
    }
}

fn stage(maximum_conversion: f64) -> ClausStageCard {
    ClausStageCard {
        temperature_k: 600.0,
        maximum_conversion,
        ratio_penalty: 0.08,
        sulfur_dew_point_k: 400.0,
        dew_margin_k: 25.0,
    }
}

fn card(layout: &ComponentLayout, stages: Vec<ClausStageCard>) -> ClausTrainCard {
    ClausTrainCard::new(source(), layout, species(), [N2, CO2], stages, i128::MAX).unwrap()
}

fn feed(layout: &ComponentLayout, rows: &[(ComponentIx, i64, i16)]) -> StreamInventory {
    StreamInventory::new(
        layout,
        rows.iter()
            .map(|&(ix, umol, carry_nmol)| (ix, MaterialAmount::Species { umol, carry_nmol })),
        [],
    )
    .unwrap()
}

fn nmol(stock: &StreamInventory, ix: ComponentIx) -> i128 {
    match stock.rows().get(&ix) {
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            i128::from(*umol) * 1000 + i128::from(*carry_nmol)
        }
        None => 0,
        _ => panic!("defined molecule expected"),
    }
}

fn weights() -> AtomicWeights {
    AtomicWeights::new(
        Digest32::of("claus-weights", b"integer"),
        &[
            (1, 1_000_000),
            (6, 12_000_000),
            (7, 14_000_000),
            (8, 16_000_000),
            (16, 32_000_000),
        ],
    )
    .unwrap()
}

fn assert_closed(
    layout: &ComponentLayout,
    card: &ClausTrainCard,
    inlet: &StreamInventory,
    run: &ClausProducts,
) {
    let outputs = [run.tail_gas.clone(), run.recovered_sulfur.clone()];
    audit_molecular_step(
        &UnitId::parse("SRU-TEST/CLAUS-1").unwrap(),
        SimTimeNs(0),
        card.reactions().card(),
        layout,
        &weights(),
        &StepMaterials {
            inflows: std::slice::from_ref(inlet),
            outflows: &outputs,
            ..Default::default()
        },
        MolecularModel::Reactions {
            matrix: card.reactions(),
            extents: &run.extents,
        },
    )
    .unwrap();
    let combined = StreamInventory::mix(layout, &outputs).unwrap();
    assert_eq!(
        combined.elements(layout).unwrap(),
        inlet.elements(layout).unwrap()
    );
    assert_eq!(
        run.inlet_sulfur_nmol,
        nmol(&run.tail_gas, H2S) + nmol(&run.tail_gas, SO2) + nmol(&run.recovered_sulfur, S)
    );
    assert_eq!(nmol(&run.tail_gas, S), 0);
    for &ix in run.recovered_sulfur.rows().keys() {
        assert!(ix == S || nmol(&run.recovered_sulfur, ix) == 0);
    }
    for report in &run.stages {
        for value in [
            report.kinetic_conversion,
            report.stoichiometric_ceiling,
            report.target_conversion,
            report.actual_conversion,
            report.quantization_residual_nmol,
        ] {
            assert!(value.is_finite());
        }
        assert!(report.inlet_ratio.is_none_or(f64::is_finite));
        assert!(report.extent.0 >= 0 && report.extent.0 <= report.maximum_extent_umol);
        assert!((0.0..=1.0).contains(&report.actual_conversion));
    }
}

#[test]
fn independently_known_claus_products_preserve_water_and_inerts() {
    let layout = layout();
    let card = card(&layout, vec![stage(0.7)]);
    let inlet = feed(
        &layout,
        &[
            (H2S, 2_000_000, 0),
            (SO2, 1_000_000, 0),
            (WATER, 100_000, 0),
            (N2, 20_000, 17),
            (CO2, 50_000, -1),
        ],
    );
    let run = card.run(&layout, &inlet).unwrap();
    assert_eq!(run.extents, [(0, ReactionExtent(700_000))]);
    assert_eq!(nmol(&run.tail_gas, H2S), 600_000_000);
    assert_eq!(nmol(&run.tail_gas, SO2), 300_000_000);
    assert_eq!(nmol(&run.tail_gas, WATER), 1_500_000_000);
    assert_eq!(nmol(&run.tail_gas, N2), 20_000_017);
    assert_eq!(nmol(&run.tail_gas, CO2), 49_999_999);
    assert_eq!(nmol(&run.recovered_sulfur, S), 2_100_000_000);
    assert_eq!(run.produced_sulfur_umol, 2_100_000);
    assert_eq!(run.acid_sulfur_recovery, Some(0.7));
    assert_eq!(run.generation_scope, HostScope::OneHost);
    assert_eq!(run.stages[0].limit, ClausStageLimit::KineticConversion);
    assert!(!run.receipts.is_empty());
    assert_closed(&layout, &card, &inlet, &run);
}

#[test]
fn staged_condensation_obeys_the_recovery_product_rule() {
    let layout = layout();
    let card = card(&layout, vec![stage(0.65), stage(0.7), stage(0.7)]);
    let inlet = feed(&layout, &[(H2S, 4_000_000, 0), (SO2, 2_000_000, 0)]);
    let run = card.run(&layout, &inlet).unwrap();
    assert_eq!(
        run.stages.iter().map(|s| s.extent.0).collect::<Vec<_>>(),
        vec![1_300_000, 490_000, 147_000],
    );
    assert_eq!(run.extents, [(0, ReactionExtent(1_937_000))]);
    assert_eq!(run.produced_sulfur_umol, 5_811_000);
    assert_eq!(nmol(&run.recovered_sulfur, S), 5_811_000_000);
    assert_eq!(nmol(&run.tail_gas, H2S), 126_000_000);
    assert_eq!(nmol(&run.tail_gas, SO2), 63_000_000);
    assert_eq!(nmol(&run.tail_gas, WATER), 3_874_000_000);
    let product_rule = 1.0 - (1.0 - 0.65) * (1.0 - 0.7) * (1.0 - 0.7);
    assert!((run.acid_sulfur_recovery.unwrap() - product_rule).abs() < 1e-15);
    assert!((run.acid_sulfur_recovery.unwrap() - 0.9685).abs() < 1e-15);
    assert_closed(&layout, &card, &inlet, &run);
}

#[test]
fn actual_ratio_changes_conversion_and_limiting_reagent_caps_extreme_feeds() {
    let layout = layout();
    let card = card(&layout, vec![stage(0.7)]);
    for (h2s, so2, ratio, expected, limit) in [
        (100, 1000, 0.1, 50, ClausStageLimit::StoichiometricCeiling),
        (2000, 1000, 2.0, 700, ClausStageLimit::KineticConversion),
        (500, 100, 5.0, 0, ClausStageLimit::ZeroConversion),
        (1000, 100, 10.0, 0, ClausStageLimit::ZeroConversion),
    ] {
        let inlet = feed(&layout, &[(H2S, h2s, 0), (SO2, so2, 0)]);
        let run = card.run(&layout, &inlet).unwrap();
        assert_eq!(run.stages[0].inlet_ratio, Some(ratio));
        assert_eq!(run.stages[0].limit, limit);
        assert_eq!(run.extents[0].1.0, expected);
        assert_eq!(
            nmol(&run.tail_gas, H2S),
            i128::from(h2s - 2 * expected) * 1000
        );
        assert_eq!(nmol(&run.tail_gas, SO2), i128::from(so2 - expected) * 1000);
        assert_eq!(
            nmol(&run.recovered_sulfur, S),
            i128::from(3 * expected) * 1000
        );
        assert_closed(&layout, &card, &inlet, &run);
    }
}

#[test]
fn missing_reactants_and_empty_feed_never_form_an_undefined_ratio() {
    let layout = layout();
    let card = card(&layout, vec![stage(0.7), stage(0.8)]);
    for rows in [
        vec![(H2S, 100, 0)],
        vec![(SO2, 100, 0)],
        vec![(N2, 100, 1)],
        vec![],
    ] {
        let inlet = feed(&layout, &rows);
        let run = card.run(&layout, &inlet).unwrap();
        assert_eq!(run.extents, [(0, ReactionExtent(0))]);
        assert_eq!(run.produced_sulfur_umol, 0);
        for report in &run.stages {
            assert_eq!(report.limit, ClausStageLimit::MissingReactant);
            assert_eq!(report.inlet_ratio, None);
            assert_eq!(report.actual_conversion, 0.0);
        }
        assert_eq!(
            run.acid_sulfur_recovery,
            if nmol(&inlet, H2S) + nmol(&inlet, SO2) == 0 {
                None
            } else {
                Some(0.0)
            }
        );
        assert_closed(&layout, &card, &inlet, &run);
    }
}

#[test]
fn incoming_elemental_sulfur_is_recovered_but_not_counted_as_new_conversion() {
    let layout = layout();
    let card = card(&layout, vec![stage(0.5)]);
    let inlet = feed(&layout, &[(H2S, 200, 0), (SO2, 100, 0), (S, 700, 123)]);
    let run = card.run(&layout, &inlet).unwrap();
    assert_eq!(run.inlet_sulfur_nmol, 1_000_123);
    assert_eq!(run.incoming_elemental_sulfur_nmol, 700_123);
    assert_eq!(run.produced_sulfur_umol, 150);
    assert_eq!(nmol(&run.recovered_sulfur, S), 850_123);
    assert_eq!(run.acid_sulfur_recovery, Some(0.5));
    assert_closed(&layout, &card, &inlet, &run);
    let sulfur_only = feed(&layout, &[(S, 7, -12)]);
    let recovered = card.run(&layout, &sulfur_only).unwrap();
    assert_eq!(nmol(&recovered.recovered_sulfur, S), 6988);
    assert_eq!(recovered.produced_sulfur_umol, 0);
    assert_eq!(recovered.acid_sulfur_recovery, None);
    assert_closed(&layout, &card, &sulfur_only, &recovered);
}

#[test]
fn signed_carries_set_the_reaction_limit_and_survive_exact_condensation() {
    let layout = layout();
    let card = card(
        &layout,
        vec![ClausStageCard {
            ratio_penalty: 0.0,
            ..stage(1.0)
        }],
    );
    let inlet = feed(
        &layout,
        &[
            (H2S, 5, -1),
            (SO2, 3, -20),
            (WATER, 4, -17),
            (S, 2, -100),
            (N2, 11, 7),
        ],
    );
    let run = card.run(&layout, &inlet).unwrap();
    assert_eq!(run.stages[0].maximum_extent_umol, 2);
    assert_eq!(run.extents[0].1.0, 2);
    for (ix, expected) in [(H2S, 999), (SO2, 980), (WATER, 7983), (N2, 11_007)] {
        assert_eq!(nmol(&run.tail_gas, ix), expected);
    }
    assert_eq!(nmol(&run.recovered_sulfur, S), 7900);
    for (ix, expected) in [(H2S, -1), (SO2, -20), (WATER, -17), (N2, 7)] {
        let MaterialAmount::Species { carry_nmol, .. } = run.tail_gas.rows()[&ix] else {
            panic!("molecular inventory");
        };
        assert_eq!(carry_nmol, expected);
    }
    assert_closed(&layout, &card, &inlet, &run);
}

#[test]
fn a_fractional_reactant_cannot_be_spent_as_a_whole_reaction_quantum() {
    let layout = layout();
    let card = card(
        &layout,
        vec![ClausStageCard {
            ratio_penalty: 0.0,
            ..stage(1.0)
        }],
    );
    for rows in [
        [(H2S, 2, -1), (SO2, 1, 0)],
        [(H2S, 2, 0), (SO2, 1, -1)],
        [(H2S, 0, 999), (SO2, 0, 500)],
    ] {
        let inlet = feed(&layout, &rows);
        let run = card.run(&layout, &inlet).unwrap();
        assert_eq!(run.extents[0].1.0, 0);
        assert_eq!(run.stages[0].limit, ClausStageLimit::IntegerGrain);
        assert!(run.stages[0].target_conversion > 0.0);
        assert_eq!(run.stages[0].actual_conversion, 0.0);
        assert!(run.stages[0].quantization_residual_nmol < 0.0);
        assert_closed(&layout, &card, &inlet, &run);
    }
}

#[test]
fn whole_extent_rounding_reports_its_actual_recovery_and_residual() {
    let layout = layout();
    let card = card(&layout, vec![stage(0.5)]);
    for (so2, expected) in [(1, 0), (3, 2)] {
        let inlet = feed(&layout, &[(H2S, 2 * so2, 0), (SO2, so2, 0)]);
        let run = card.run(&layout, &inlet).unwrap();
        assert_eq!(run.extents[0].1.0, expected);
        let report = run.stages[0];
        assert_eq!(report.target_conversion, 0.5);
        assert_eq!(report.actual_conversion, expected as f64 / so2 as f64);
        assert_eq!(
            report.quantization_residual_nmol,
            (3 * expected) as f64 * 1000.0 - 0.5 * (3 * so2) as f64 * 1000.0
        );
        assert_closed(&layout, &card, &inlet, &run);
    }
}

#[test]
fn capacity_counts_signed_carries_and_preexisting_elemental_sulfur() {
    let layout = layout();
    let card =
        ClausTrainCard::new(source(), &layout, species(), [], vec![stage(0.7)], 4000).unwrap();
    let at_capacity = feed(&layout, &[(H2S, 2, -1), (SO2, 1, 1), (S, 1, 0)]);
    let run = card.run(&layout, &at_capacity).unwrap();
    assert_eq!(run.inlet_sulfur_nmol, 4000);
    assert_closed(&layout, &card, &at_capacity, &run);
    let over = feed(&layout, &[(H2S, 2, -1), (SO2, 1, 1), (S, 1, 1)]);
    let error = card.run(&layout, &over).unwrap_err();
    assert_eq!(
        error,
        SruError::CapacityExceeded {
            actual_sulfur_nmol: 4001,
            maximum_sulfur_nmol: 4000,
        }
    );
    assert_eq!(error.refusal_code(), Some(111));
    assert_eq!(error.raised_by(), "forl-unitops");
}

#[test]
fn dew_point_margin_is_enforced_at_the_declared_stage_temperature() {
    let layout = layout();
    let boundary = ClausStageCard {
        temperature_k: 425.0,
        ..stage(0.7)
    };
    ClausTrainCard::new(source(), &layout, species(), [], vec![boundary], 1000).unwrap();
    let cold = ClausStageCard {
        temperature_k: 424.999,
        ..boundary
    };
    let error = ClausTrainCard::new(
        source(),
        &layout,
        species(),
        [],
        vec![stage(0.7), cold],
        1000,
    )
    .unwrap_err();
    assert_eq!(error, SruError::BelowSulfurDewPoint { stage: 1 });
    assert_eq!(error.refusal_code(), Some(110));
    for invalid in [
        ClausStageCard {
            temperature_k: f64::NAN,
            ..boundary
        },
        ClausStageCard {
            maximum_conversion: 1.01,
            ..boundary
        },
        ClausStageCard {
            maximum_conversion: -0.01,
            ..boundary
        },
        ClausStageCard {
            ratio_penalty: -1.0,
            ..boundary
        },
        ClausStageCard {
            sulfur_dew_point_k: 0.0,
            ..boundary
        },
        ClausStageCard {
            dew_margin_k: f64::INFINITY,
            ..boundary
        },
    ] {
        let error =
            ClausTrainCard::new(source(), &layout, species(), [], vec![invalid], 1000).unwrap_err();
        assert_eq!(error, SruError::InvalidStage { stage: 0 });
        assert_eq!(error.refusal_code(), Some(902));
    }
    for stages in [vec![], vec![boundary; 33]] {
        assert_eq!(
            ClausTrainCard::new(source(), &layout, species(), [], stages, 1000,).unwrap_err(),
            SruError::InvalidCard
        );
    }
    assert_eq!(
        ClausTrainCard::new(source(), &layout, species(), [], vec![boundary], -1,).unwrap_err(),
        SruError::InvalidCard
    );
}

#[test]
fn undefined_sulfur_chemistry_and_free_traces_are_refused() {
    let layout = layout();
    let card = card(&layout, vec![stage(0.7)]);
    let unknown = feed(&layout, &[(COS, 1, 0)]);
    let error = card.run(&layout, &unknown).unwrap_err();
    assert_eq!(error, SruError::UnexpectedComponent(COS));
    assert_eq!(error.refusal_code(), Some(106));
    assert_eq!(
        ClausTrainCard::new(source(), &layout, species(), [COS], vec![stage(0.7)], 1000,)
            .unwrap_err(),
        SruError::SulfurBearingInert(COS)
    );
    let trace = StreamInventory::new(&layout, [], [(TraceAccount::SodiumChloride, 1)]).unwrap();
    assert_eq!(
        card.run(&layout, &trace).unwrap_err(),
        SruError::TraceInventory
    );
    let ammonia = feed(&layout, &[(NH3, 10, -1), (O2, 5, 1)]);
    assert!(matches!(
        card.run(&layout, &ammonia),
        Err(SruError::UnexpectedComponent(_))
    ));
    let explicit_pass = ClausTrainCard::new(
        source(),
        &layout,
        species(),
        [NH3, O2],
        vec![stage(0.7)],
        1000,
    )
    .unwrap();
    let unchanged = explicit_pass.run(&layout, &ammonia).unwrap();
    assert_eq!(nmol(&unchanged.tail_gas, NH3), 9999);
    assert_eq!(nmol(&unchanged.tail_gas, O2), 5001);
    assert_closed(&layout, &explicit_pass, &ammonia, &unchanged);
}

#[test]
fn sulfur_slot_and_active_roles_require_exact_tokens_and_atom_vectors() {
    let layout = layout();
    let wrong = SruSpecies {
        hydrogen_sulfide: N2,
        ..species()
    };
    assert_eq!(
        ClausTrainCard::new(source(), &layout, wrong, [], vec![stage(0.7)], 1000,).unwrap_err(),
        SruError::WrongSpecies(N2)
    );
    let duplicate = SruSpecies {
        water: H2S,
        ..species()
    };
    assert_eq!(
        ClausTrainCard::new(source(), &layout, duplicate, [], vec![stage(0.7)], 1000,).unwrap_err(),
        SruError::DuplicateComponent(H2S)
    );
    for inerts in [vec![N2, N2], vec![H2S]] {
        assert!(matches!(
            ClausTrainCard::new(source(), &layout, species(), inerts, vec![stage(0.7)], 1000,),
            Err(SruError::DuplicateComponent(_))
        ));
    }
    for altered in [
        layout_with_sulfur(b"wrong-token", "S8", &[(16, 8)]),
        layout_with_sulfur(b"wrong-formula", "S", &[(16, 2)]),
    ] {
        assert_eq!(
            ClausTrainCard::new(source(), &altered, species(), [], vec![stage(0.7)], 1000,)
                .unwrap_err(),
            SruError::WrongSpecies(S)
        );
    }
}

#[test]
fn large_off_ratio_penalty_clamps_to_finite_zero_conversion() {
    let layout = layout();
    let card = card(
        &layout,
        vec![ClausStageCard {
            ratio_penalty: f64::MAX,
            ..stage(0.7)
        }],
    );
    let inlet = feed(&layout, &[(H2S, i64::MAX, -1), (SO2, 0, 1)]);
    let run = card.run(&layout, &inlet).unwrap();
    assert_eq!(run.extents[0].1.0, 0);
    assert_eq!(run.stages[0].kinetic_conversion, 0.0);
    assert_eq!(run.stages[0].limit, ClausStageLimit::ZeroConversion);
    assert_closed(&layout, &card, &inlet, &run);
}

#[test]
fn product_representation_overflow_refuses_without_reducing_conversion() {
    let layout = layout();
    let card = card(&layout, vec![stage(1.0)]);
    let inlet = feed(&layout, &[(H2S, 2, 0), (SO2, 1, 0), (WATER, i64::MAX, 0)]);
    let error = card.run(&layout, &inlet).unwrap_err();
    assert_eq!(error, SruError::Overflow);
    assert_eq!(error.refusal_code(), Some(102));
    let sulfur_overflow = feed(&layout, &[(H2S, 2, 0), (SO2, 1, 0), (S, i64::MAX, 0)]);
    assert_eq!(
        card.run(&layout, &sulfur_overflow)
            .unwrap_err()
            .refusal_code(),
        Some(102)
    );
}

#[test]
fn configuration_identity_covers_the_entire_declared_stage_law_and_capacity() {
    let layout = layout();
    let base =
        ClausTrainCard::new(source(), &layout, species(), [N2], vec![stage(0.7)], 6000).unwrap();
    for changed in [
        ClausStageCard {
            temperature_k: 601.0,
            ..stage(0.7)
        },
        ClausStageCard {
            maximum_conversion: 0.6,
            ..stage(0.7)
        },
        ClausStageCard {
            ratio_penalty: 0.1,
            ..stage(0.7)
        },
        ClausStageCard {
            sulfur_dew_point_k: 401.0,
            ..stage(0.7)
        },
        ClausStageCard {
            dew_margin_k: 26.0,
            ..stage(0.7)
        },
    ] {
        let revised =
            ClausTrainCard::new(source(), &layout, species(), [N2], vec![changed], 6000).unwrap();
        assert_ne!(base.configuration_digest(), revised.configuration_digest());
    }
    let capacity =
        ClausTrainCard::new(source(), &layout, species(), [N2], vec![stage(0.7)], 6001).unwrap();
    assert_ne!(base.configuration_digest(), capacity.configuration_digest());
    let inert = ClausTrainCard::new(
        source(),
        &layout,
        species(),
        [CO2, N2],
        vec![stage(0.7)],
        6000,
    )
    .unwrap();
    assert_ne!(base.configuration_digest(), inert.configuration_digest());
    let same = ClausTrainCard::new(
        source(),
        &layout,
        species(),
        [N2, CO2],
        vec![stage(0.7)],
        6000,
    )
    .unwrap();
    assert_eq!(inert.configuration_digest(), same.configuration_digest());
}

#[test]
fn rebind_and_repeat_preserve_products_and_independent_extent_replay() {
    let layout = layout();
    let original = card(&layout, vec![stage(0.65), stage(0.7)]);
    let digest = original.configuration_digest();
    let inlet = feed(&layout, &[(H2S, 4000, -2), (SO2, 2000, -1), (N2, 7, 23)]);
    let first = original.run(&layout, &inlet).unwrap();
    assert_closed(&layout, &original, &inlet, &first);
    let replacement = UnitCardRef {
        digest: Digest32::of("claus-rebound", b"network"),
        ..source()
    };
    let rebound = original.rebind(&layout, replacement.clone()).unwrap();
    assert_eq!(rebound.reactions().card(), &replacement);
    assert_eq!(digest, rebound.configuration_digest());
    let second = rebound.run(&layout, &inlet).unwrap();
    assert_eq!(first.extents, second.extents);
    assert_eq!(first.stages, second.stages);
    assert_eq!(first.tail_gas, second.tail_gas);
    assert_eq!(first.recovered_sulfur, second.recovered_sulfur);
    assert_eq!(first.receipts, second.receipts);
    assert_closed(&layout, &rebound, &inlet, &second);
    let mut invented = second.extents;
    invented[0].1.0 += 1;
    assert!(
        audit_molecular_step(
            &UnitId::parse("SRU-TEST/CLAUS-1").unwrap(),
            SimTimeNs(0),
            rebound.reactions().card(),
            &layout,
            &weights(),
            &StepMaterials {
                inflows: std::slice::from_ref(&inlet),
                outflows: &[second.tail_gas, second.recovered_sulfur],
                ..Default::default()
            },
            MolecularModel::Reactions {
                matrix: rebound.reactions(),
                extents: &invented
            },
        )
        .is_err()
    );
    let changed_layout = layout_with_sulfur(b"other-revision", "S", &[(16, 1)]);
    let empty = feed(&changed_layout, &[]);
    assert_eq!(
        rebound.run(&changed_layout, &empty).unwrap_err(),
        SruError::LayoutMismatch
    );
    assert_eq!(
        rebound.rebind(&changed_layout, source()).unwrap_err(),
        SruError::LayoutMismatch
    );
}
