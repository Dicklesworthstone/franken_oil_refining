#[allow(dead_code)]
#[path = "../examples/blend_recipe.rs"]
mod fixture;

use fixture::{
    FG_PER_GRAM, Materials, OIL, TEMPERATURE_MK, card, class, dependency, digest,
    make_farm, opening_farm, profile, request, seed, sulfur, tank,
};
use forl_flowsheet::network::{MaterialAmount, ReferenceKind, SimTimeNs};
use forl_flowsheet::settlement::IntegerApportioner;
use forl_tankage::{
    BlendGrade, CharacterizedBlendError, CoverageVerdict, DrawFraction, ReceiptInput,
    RefutasCard, TankContents, TankFarm,
};
use forl_world::blend_search::{
    BlendCandidateRejectionKind as Rejection, BlendExecution, BlendRequirements,
    BlendSearchCompleteness as Completeness, BlendSearchError, BlendSourceOptions,
    CharacterizedBlendRequirements, execute_blend_proposal, search_blend,
};
use std::collections::BTreeMap;

fn elements(spec: &forl_tankage::ElementQualitySpec) -> BlendRequirements<'_> {
    BlendRequirements { elements: spec, characterized: None }
}

fn atoms(farm: &TankFarm<'_>) -> [i128; 7] {
    let mut result = [0_i128; 7];
    for tank in farm.tanks().values() {
        if let Some(MaterialAmount::Attributed { bulk_umol, ash_ug }) = tank.inventory().rows().get(&OIL) {
            for (total, amount) in result.iter_mut().zip(bulk_umol) { *total += i128::from(*amount); }
            assert_eq!(*ash_ug, 0);
        }
    }
    result
}

#[test]
fn corrective_recipe_uses_actual_integer_grains_and_search_leaves_stock_untouched() {
    let m = Materials::new();
    let farm = opening_farm(&m);
    let before = farm.digest();
    let spec = sulfur(50_000);
    let report = search_blend(&farm, request(7), elements(&spec)).unwrap();
    assert_eq!(farm.digest(), before);
    assert_eq!(report.completeness(), Completeness::Exhaustive);
    assert_eq!(report.total_candidates(), 7);
    assert_eq!(report.examined(), 7);
    assert_eq!(report.feasible(), 2);
    assert_eq!(report.rejected()[&Rejection::ElementQuality], 5);
    let chosen = report.best().unwrap();
    assert_eq!(chosen.draws()[0].fraction, DrawFraction::new(5, 1).unwrap());
    // A nominal 2/3 draw would be exactly 400 g. Actual integer allocation
    // leaves 33,333,333 carbon umol = 399.999996 g in that draw, so it fails
    // 40 / 799.999996 <= 5%. The next admitted grid point draws 500.000004 g.
    assert_eq!(chosen.moved_mass_fg(), 500_000_004_000_000_000);
    assert_eq!(chosen.penalty_mass_fg(), chosen.moved_mass_fg());
    assert_eq!(chosen.final_mass_fg(), 900_000_004_000_000_000);
    assert_eq!(chosen.element_quality().checks()[0].element_mass_fg, 40 * FG_PER_GRAM);
    assert_eq!(chosen.opening_farm_digest(), before);
    assert_ne!(chosen.projected_farm_digest(), before);
}

#[test]
fn execution_rechecks_native_movement_and_preserves_atoms_and_release_semantics() {
    let m = Materials::new();
    let mut farm = opening_farm(&m);
    let release = digest("released-stock");
    farm.release(&tank(1), release, 600 * FG_PER_GRAM).unwrap();
    farm.release(&tank(3), release, 400 * FG_PER_GRAM).unwrap();
    let before = farm.digest();
    let opening_atoms = atoms(&farm);
    let spec = sulfur(50_000);
    let report = search_blend(&farm, request(7), elements(&spec)).unwrap();
    assert_eq!(farm.digest(), before);
    let chosen = report.best().unwrap();
    let executed = execute_blend_proposal(&mut farm, chosen, elements(&spec)).unwrap();
    assert_eq!(farm.digest(), chosen.projected_farm_digest());
    assert_eq!(executed.digest(), chosen.execution_digest());
    assert_eq!(executed.physical().quality, *chosen.element_quality());
    assert_eq!(atoms(&farm), opening_atoms);
    assert_eq!(opening_atoms, [80_000_000, 0, 1_250_000, 0, 0, 0, 0]);
    assert_eq!(farm.tank(&tank(1)).unwrap().mass_fg(), 99_999_996_000_000_000);
    assert_eq!(farm.tank(&tank(1)).unwrap().generation(), 0);
    assert_eq!(farm.tank(&tank(1)).unwrap().coverage().unwrap().remaining_fg(), 99_999_996_000_000_000);
    assert_eq!(farm.tank(&tank(3)).unwrap().generation(), 1);
    assert!(matches!(farm.check_coverage(&tank(3), release, 1).unwrap(), CoverageVerdict::StaleGeneration { .. }));
    let after = farm.digest();
    assert!(matches!(execute_blend_proposal(&mut farm, chosen, elements(&spec)), Err(BlendSearchError::StaleFarm { .. })));
    assert_eq!(farm.digest(), after);
}

#[test]
fn nonlinear_grade_changes_recipe_and_returns_profiles_for_following_operations() {
    let m = Materials::new();
    let mut farm = opening_farm(&m);
    let profiles = BTreeMap::from([(tank(1), profile(&m, &farm, 1, 10.0))]);
    let heel = profile(&m, &farm, 3, 380.0);
    let spec = sulfur(50_000);
    let rule = card();
    let grade = BlendGrade::new(TEMPERATURE_MK, [29.0, 32.0]).unwrap();
    let requirements = BlendRequirements {
        elements: &spec,
        characterized: Some(CharacterizedBlendRequirements {
            source_profiles: &profiles, heel_profile: Some(&heel), card: &rule, grade: &grade,
        }),
    };
    let report = search_blend(&farm, request(7), requirements).unwrap();
    assert_eq!(report.feasible(), 1);
    assert_eq!(report.rejected()[&Rejection::ElementQuality], 5);
    assert_eq!(report.rejected()[&Rejection::Viscosity], 1);
    let chosen = report.best().unwrap();
    assert_eq!(chosen.draws()[0].fraction, DrawFraction::new(1, 0).unwrap());
    assert_eq!(chosen.moved_mass_fg(), 600 * FG_PER_GRAM);
    assert_eq!(chosen.final_mass_fg(), 1000 * FG_PER_GRAM);
    // Independent Refutas evaluation at mass weights 0.4 and 0.6.
    assert!((chosen.viscosity_quality().unwrap().viscosity_cst() - 30.121_417_188_930_597).abs() < 1e-9);
    let BlendExecution::Characterized(executed) = execute_blend_proposal(&mut farm, chosen, requirements).unwrap() else {
        panic!("characterized mode must preserve its full witness");
    };
    executed.destination_profile.check(&farm, &tank(3)).unwrap();
    executed.remaining_profiles[&tank(1)].check(&farm, &tank(1)).unwrap();
    assert!(farm.tank(&tank(3)).unwrap().coverage().is_none());
}

#[test]
fn finite_budget_distinguishes_no_incumbent_from_complete_grid_infeasibility() {
    let m = Materials::new();
    let farm = opening_farm(&m);
    let spec = sulfur(50_000);
    let truncated = search_blend(&farm, request(5), elements(&spec)).unwrap();
    assert_eq!(truncated.examined(), 5);
    assert_eq!(truncated.total_candidates(), 7);
    assert_eq!(truncated.completeness(), Completeness::BudgetExhausted);
    assert!(truncated.best().is_none());
    let incumbent = search_blend(&farm, request(6), elements(&spec)).unwrap();
    assert_eq!(incumbent.completeness(), Completeness::BudgetExhausted);
    assert!(incumbent.best().is_some());
    let complete = search_blend(&farm, request(700), elements(&spec)).unwrap();
    assert_eq!(complete.examined(), 7);
    assert_eq!(complete.completeness(), Completeness::Exhaustive);
    assert_ne!(truncated.digest(), incumbent.digest());
    assert_ne!(incumbent.digest(), complete.digest());
    let stricter = sulfur(30_000);
    let impossible = search_blend(&farm, request(7), elements(&stricter)).unwrap();
    assert_eq!(impossible.completeness(), Completeness::Exhaustive);
    assert!(impossible.best().is_none());
    assert_eq!(impossible.rejected()[&Rejection::ElementQuality], 7);
}

#[test]
fn physical_heel_and_capacity_limit_recipe_choices_without_mutating_farm() {
    let m = Materials::new();
    let mut source = seed(1, m.oil(50_000_000, 0));
    source.spec.envelope.heel_fg = 100 * FG_PER_GRAM;
    let farm = make_farm(&m, vec![source, seed(3, m.oil(30_000_000, 1_250_000))]);
    let before = farm.digest();
    let spec = sulfur(50_000);
    let report = search_blend(&farm, request(7), elements(&spec)).unwrap();
    // The 5/6 grain-exact draw leaves 99.999996 g, below the declared 100 g
    // heel. A rounded nominal-mass search would incorrectly accept it.
    assert!(report.best().is_none());
    assert_eq!(report.rejected()[&Rejection::WithdrawalFloor], 2);
    assert_eq!(farm.digest(), before);

    let mut destination = seed(3, m.oil(30_000_000, 1_250_000));
    destination.spec.envelope.maximum_fg = 900 * FG_PER_GRAM;
    let farm = make_farm(&m, vec![seed(1, m.oil(50_000_000, 0)), destination]);
    let report = search_blend(&farm, request(7), elements(&spec)).unwrap();
    assert!(report.best().is_none());
    assert_eq!(report.rejected()[&Rejection::DestinationCapacity], 2);
}

#[test]
fn canonical_source_and_fraction_order_resolves_equal_mass_ties_reproducibly() {
    let m = Materials::new();
    let farm = make_farm(&m, vec![seed(1, m.oil(10_000_000, 0)), seed(2, m.oil(10_000_000, 0)), seed(3, m.empty())]);
    let spec = sulfur(0);
    let mut a = request(4);
    a.final_mass_range_fg = [120 * FG_PER_GRAM, 120 * FG_PER_GRAM];
    a.sources = [1, 2].into_iter().map(|number| BlendSourceOptions {
        tank: tank(number), fractions: vec![DrawFraction::new(0, 1).unwrap(), DrawFraction::new(1, 0).unwrap()],
        penalty_per_mass: 1,
    }).collect();
    let mut b = a.clone();
    b.sources.reverse();
    for source in &mut b.sources { source.fractions.reverse(); }
    let a = search_blend(&farm, a, elements(&spec)).unwrap();
    let b = search_blend(&farm, b, elements(&spec)).unwrap();
    assert_eq!(a, b);
    assert_eq!(a.feasible(), 2);
    let best = a.best().unwrap();
    assert_eq!(best.draws()[0].source, tank(1));
    assert_eq!(best.draws()[0].fraction, DrawFraction::new(0, 1).unwrap());
    assert_eq!(best.draws()[1].fraction, DrawFraction::new(1, 0).unwrap());
}

#[test]
fn declared_preferences_use_actual_mass_and_can_select_a_different_source() {
    let m = Materials::new();
    let farm = make_farm(&m, vec![seed(1, m.oil(10_000_000, 0)), seed(2, m.oil(10_000_000, 0)), seed(3, m.empty())]);
    let spec = sulfur(0);
    let mut settings = request(4);
    settings.final_mass_range_fg = [120 * FG_PER_GRAM, 120 * FG_PER_GRAM];
    settings.sources = [1, 2].into_iter().map(|number| BlendSourceOptions {
        tank: tank(number), fractions: vec![DrawFraction::new(0, 1).unwrap(), DrawFraction::new(1, 0).unwrap()],
        penalty_per_mass: if number == 1 { 2 } else { 3 },
    }).collect();
    let report = search_blend(&farm, settings, elements(&spec)).unwrap();
    let best = report.best().unwrap();
    assert_eq!(best.draws()[0].fraction, DrawFraction::new(1, 0).unwrap());
    assert_eq!(best.draws()[1].fraction, DrawFraction::new(0, 1).unwrap());
    assert_eq!(best.penalty_mass_fg(), 240 * FG_PER_GRAM);
    assert_eq!(best.moved_mass_fg(), 120 * FG_PER_GRAM);
}

#[test]
fn valid_zero_draw_preserves_existing_good_product_but_empty_product_is_rejected() {
    let m = Materials::new();
    let mut farm = make_farm(&m, vec![seed(1, m.empty()), seed(3, m.oil(10_000_000, 0))]);
    let before = farm.digest();
    let spec = sulfur(0);
    let mut settings = request(1);
    settings.sources[0].fractions = vec![DrawFraction::new(0, 1).unwrap()];
    settings.final_mass_range_fg = [120 * FG_PER_GRAM, 120 * FG_PER_GRAM];
    let report = search_blend(&farm, settings.clone(), elements(&spec)).unwrap();
    let chosen = report.best().unwrap();
    assert_eq!(chosen.moved_mass_fg(), 0);
    execute_blend_proposal(&mut farm, chosen, elements(&spec)).unwrap();
    assert_eq!(farm.digest(), before);

    let empty = make_farm(&m, vec![seed(1, m.empty()), seed(3, m.empty())]);
    settings.final_mass_range_fg = [0, 120 * FG_PER_GRAM];
    let report = search_blend(&empty, settings, elements(&spec)).unwrap();
    assert!(report.best().is_none());
    assert_eq!(report.rejected()[&Rejection::EmptyProduct], 1);
}

#[test]
fn changed_farm_or_quality_inputs_refuse_execution_before_any_mutation() {
    let m = Materials::new();
    let mut farm = opening_farm(&m);
    let spec = sulfur(50_000);
    let report = search_blend(&farm, request(7), elements(&spec)).unwrap();
    let chosen = report.best().unwrap();
    let before = farm.digest();
    let other_spec = sulfur(60_000);
    assert!(matches!(execute_blend_proposal(&mut farm, chosen, elements(&other_spec)), Err(BlendSearchError::ChangedRequirements { .. })));
    assert_eq!(farm.digest(), before);
    farm.receive(&tank(1), SimTimeNs(0), vec![ReceiptInput {
        id: ReferenceKind::parse("new-stock").unwrap(), segregation: class(),
        contents: TankContents::plain(m.oil(1, 0)),
    }]).unwrap();
    let changed = farm.digest();
    assert!(matches!(execute_blend_proposal(&mut farm, chosen, elements(&spec)), Err(BlendSearchError::StaleFarm { .. })));
    assert_eq!(farm.digest(), changed);
}

#[test]
fn changed_nonlinear_model_grade_or_profile_cannot_reuse_checked_proposal() {
    let m = Materials::new();
    let mut farm = opening_farm(&m);
    let profiles = BTreeMap::from([(tank(1), profile(&m, &farm, 1, 10.0))]);
    let heel = profile(&m, &farm, 3, 380.0);
    let spec = sulfur(50_000);
    let rule = card();
    let grade = BlendGrade::new(TEMPERATURE_MK, [0.0, 40.0]).unwrap();
    let requirements = BlendRequirements { elements: &spec, characterized: Some(CharacterizedBlendRequirements {
        source_profiles: &profiles, heel_profile: Some(&heel), card: &rule, grade: &grade,
    }) };
    let report = search_blend(&farm, request(7), requirements).unwrap();
    let best = report.best().unwrap();
    let before = farm.digest();
    let other_grade = BlendGrade::new(TEMPERATURE_MK, [0.0, 32.0]).unwrap();
    let other_rule = RefutasCard::new(dependency("another-model-edition"), TEMPERATURE_MK, [0.3, 2_000.0]).unwrap();
    let other_profiles = BTreeMap::from([(tank(1), profile(&m, &farm, 1, 11.0))]);
    for changed in [
        CharacterizedBlendRequirements { grade: &other_grade, ..requirements.characterized.unwrap() },
        CharacterizedBlendRequirements { card: &other_rule, ..requirements.characterized.unwrap() },
        CharacterizedBlendRequirements { source_profiles: &other_profiles, ..requirements.characterized.unwrap() },
    ] {
        assert!(matches!(execute_blend_proposal(&mut farm, best, BlendRequirements {
            elements: &spec, characterized: Some(changed),
        }), Err(BlendSearchError::ChangedRequirements { .. })));
        assert_eq!(farm.digest(), before);
    }
}

#[test]
fn missing_stale_or_out_of_domain_characterization_is_an_error_not_infeasibility() {
    let m = Materials::new();
    let farm = opening_farm(&m);
    let profiles = BTreeMap::from([(tank(1), profile(&m, &farm, 1, 10.0))]);
    let heel = profile(&m, &farm, 3, 380.0);
    let spec = sulfur(50_000);
    let rule = card();
    let grade = BlendGrade::new(TEMPERATURE_MK, [0.0, 1000.0]).unwrap();
    let requirements = BlendRequirements { elements: &spec, characterized: Some(CharacterizedBlendRequirements {
        source_profiles: &profiles, heel_profile: Some(&heel), card: &rule, grade: &grade,
    }) };
    let missing = BlendRequirements { elements: &spec, characterized: Some(CharacterizedBlendRequirements {
        heel_profile: None, ..requirements.characterized.unwrap()
    }) };
    assert!(matches!(search_blend(&farm, request(7), missing), Err(BlendSearchError::Characterized(CharacterizedBlendError::MissingHeelProfile(_)))));
    let narrow = RefutasCard::new(dependency("narrow-domain"), TEMPERATURE_MK, [0.3, 100.0]).unwrap();
    let outside = BlendRequirements { elements: &spec, characterized: Some(CharacterizedBlendRequirements {
        card: &narrow, ..requirements.characterized.unwrap()
    }) };
    assert!(matches!(search_blend(&farm, request(7), outside), Err(BlendSearchError::Characterized(CharacterizedBlendError::Rule(_)))));

    let mut changed = farm.clone();
    changed.withdraw(&tank(1), SimTimeNs(0), DrawFraction::new(1, 1).unwrap(), &IntegerApportioner).unwrap();
    assert!(matches!(search_blend(&changed, request(7), requirements), Err(BlendSearchError::Characterized(CharacterizedBlendError::Profile(_)))));
    assert_eq!(farm.tank(&tank(1)).unwrap().mass_fg(), 600 * FG_PER_GRAM);
}

#[test]
fn invalid_grid_requests_are_rejected_before_exploration() {
    let m = Materials::new();
    let farm = opening_farm(&m);
    let spec = sulfur(50_000);
    let before = farm.digest();
    assert!(matches!(search_blend(&farm, request(0), elements(&spec)), Err(BlendSearchError::ZeroBudget)));
    let mut bad = request(1);
    bad.sources.clear();
    assert!(matches!(search_blend(&farm, bad, elements(&spec)), Err(BlendSearchError::EmptySources)));
    let mut bad = request(1);
    bad.final_mass_range_fg = [2, 1];
    assert!(matches!(search_blend(&farm, bad, elements(&spec)), Err(BlendSearchError::InvalidMassRange)));
    let mut bad = request(1);
    bad.sources.push(bad.sources[0].clone());
    assert!(matches!(search_blend(&farm, bad, elements(&spec)), Err(BlendSearchError::DuplicateSource(_))));
    let mut bad = request(1);
    bad.sources[0].fractions.clear();
    assert!(matches!(search_blend(&farm, bad, elements(&spec)), Err(BlendSearchError::EmptySourceOptions(_))));
    let mut bad = request(1);
    bad.sources[0].fractions = vec![DrawFraction::new(1, 1).unwrap(), DrawFraction::new(2, 2).unwrap()];
    assert!(matches!(search_blend(&farm, bad, elements(&spec)), Err(BlendSearchError::DuplicateFraction(_))));
    let mut bad = request(1);
    bad.sources[0].tank = tank(3);
    assert!(matches!(search_blend(&farm, bad, elements(&spec)), Err(BlendSearchError::DestinationIsSource(_))));
    let mut bad = request(1);
    bad.sources[0].tank = tank(2);
    assert!(matches!(search_blend(&farm, bad, elements(&spec)), Err(BlendSearchError::UnknownTank(_))));
    assert_eq!(farm.digest(), before);
}

#[test]
fn score_and_grid_cardinality_overflow_refuse_without_false_search_results() {
    let m = Materials::new();
    let mut huge = seed(1, m.oil(i64::MAX, 0));
    huge.spec.envelope.maximum_fg = u128::MAX;
    let mut destination = seed(3, m.empty());
    destination.spec.envelope.maximum_fg = u128::MAX;
    let farm = make_farm(&m, vec![huge, destination]);
    let before = farm.digest();
    let spec = sulfur(0);
    let mut settings = request(1);
    settings.sources[0].fractions = vec![DrawFraction::new(1, 0).unwrap()];
    settings.sources[0].penalty_per_mass = u64::MAX;
    settings.final_mass_range_fg = [0, u128::MAX];
    assert!(matches!(search_blend(&farm, settings, elements(&spec)), Err(BlendSearchError::ScoreOverflow)));
    assert_eq!(farm.digest(), before);

    let mut seeds = vec![seed(3, m.empty())];
    let mut settings = request(1);
    settings.sources.clear();
    for number in 10..138 {
        seeds.push(seed(number, m.empty()));
        settings.sources.push(BlendSourceOptions {
            tank: tank(number), fractions: vec![DrawFraction::new(0, 1).unwrap(), DrawFraction::new(1, 0).unwrap()],
            penalty_per_mass: 0,
        });
    }
    let farm = make_farm(&m, seeds);
    assert!(matches!(search_blend(&farm, settings, elements(&spec)), Err(BlendSearchError::CardinalityOverflow)));
}
