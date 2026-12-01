use forl_stream::ComponentIx;
use forl_unitops::fug::{
    FugError, FugFeed, KeyRecoverySpec, UnderwoodOptions, design_column,
    design_column_at_reflux_multiple, fenske_minimum_stages, fenske_recoveries,
    gilliland_effective_stages, gilliland_required_stages, underwood_minimum_reflux,
};
use forl_unitops::kremser::{KremserError, absorbed_fraction, factor_fraction, stripped_fraction};

fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "actual={actual:.17e}, expected={expected:.17e}, tolerance={tolerance:.4e}"
    );
}

fn binary() -> Vec<FugFeed> {
    vec![
        FugFeed {
            component: ComponentIx(0),
            amount_nmol: 500,
            relative_volatility: 2.5,
        },
        FugFeed {
            component: ComponentIx(1),
            amount_nmol: 500,
            relative_volatility: 1.0,
        },
    ]
}

fn keys() -> KeyRecoverySpec {
    KeyRecoverySpec {
        light_key: ComponentIx(0),
        heavy_key: ComponentIx(1),
        light_to_distillate: 0.95,
        heavy_to_distillate: 0.05,
    }
}

fn options() -> UnderwoodOptions {
    UnderwoodOptions {
        feed_liquid_fraction: 1.0,
        root_tolerance: 1e-14,
        iteration_budget: 64,
    }
}

#[test]
fn kremser_oracles_unity_continuity_and_slope() {
    assert_eq!(factor_fraction(5, 1.0).unwrap(), 5.0 / 6.0);
    close(factor_fraction(5, 0.5).unwrap(), 31.0 / 63.0, 2e-15);
    close(factor_fraction(5, 2.0).unwrap(), 62.0 / 63.0, 2e-15);
    let low = factor_fraction(5, 1.0 - 1e-6).unwrap();
    let high = factor_fraction(5, 1.0 + 1e-6).unwrap();
    close((high - low) / 2e-6, 5.0 / 12.0, 1e-9);
    assert!(low < 5.0 / 6.0 && high > 5.0 / 6.0);
    close(
        factor_fraction(5, 1.0 + f64::EPSILON).unwrap(),
        5.0 / 6.0,
        2e-15,
    );
    close(
        factor_fraction(5, 1.0 - f64::EPSILON).unwrap(),
        5.0 / 6.0,
        2e-15,
    );

    let textbook_at_unity = (1.0_f64.powi(6) - 1.0) / (1.0_f64.powi(6) - 1.0);
    assert!(textbook_at_unity.is_nan());
}

#[test]
fn kremser_zero_flow_precedence_and_stripper_duality() {
    assert_eq!(absorbed_fraction(5, 0.0, 10.0, 0.0).unwrap(), 0.0);
    assert_eq!(absorbed_fraction(5, 10.0, 0.0, 0.0).unwrap(), 0.0);
    assert_eq!(absorbed_fraction(5, 10.0, 10.0, 0.0).unwrap(), 1.0);
    assert_eq!(absorbed_fraction(0, 10.0, 10.0, 0.0).unwrap(), 0.0);
    assert_eq!(factor_fraction(5, 0.0).unwrap(), 0.0);
    assert_eq!(stripped_fraction(5, 10.0, 10.0, 0.0).unwrap(), 0.0);
    assert_eq!(stripped_fraction(5, 0.0, 10.0, 10.0).unwrap(), 0.0);
    assert_eq!(stripped_fraction(5, 10.0, 0.0, 10.0).unwrap(), 0.0);
    assert_eq!(absorbed_fraction(5, 700.0, 350.0, 2.0).unwrap(), 5.0 / 6.0);
    close(
        absorbed_fraction(5, 700.0, 700.0, 2.0).unwrap(),
        31.0 / 63.0,
        2e-15,
    );
    close(
        stripped_fraction(5, 700.0, 700.0, 2.0).unwrap(),
        62.0 / 63.0,
        2e-15,
    );
}

#[test]
fn kremser_extreme_factors_and_intermediate_overflow_are_finite() {
    assert_eq!(factor_fraction(5, f64::INFINITY).unwrap(), 1.0);
    assert_eq!(factor_fraction(5, f64::MAX).unwrap(), 1.0);
    assert_eq!(factor_fraction(0, f64::INFINITY).unwrap(), 0.0);
    close(factor_fraction(5, 1e-300).unwrap() / 1e-300, 1.0, 1e-12);
    // K*V would overflow, although the physical absorption factor is 1e-300.
    close(
        absorbed_fraction(5, 1e300, 1e300, 1e300).unwrap() / 1e-300,
        1.0,
        1e-12,
    );
    // K*V would underflow. Reciprocal stripping still preserves the small fraction.
    close(
        stripped_fraction(5, 1e-300, 1e-300, 1e-300).unwrap() / 1e-300,
        1.0,
        1e-12,
    );
    assert_eq!(absorbed_fraction(5, 1e300, 1e-300, 1e-300).unwrap(), 1.0);
    assert_eq!(stripped_fraction(5, 1e300, 1e-300, 1e-300).unwrap(), 0.0);
    for factor in [1e-200, 0.5, 1.0, 2.0, 1e200] {
        let expected = if factor <= 1.0 {
            factor / (1.0 + factor)
        } else {
            1.0 / (1.0 + 1.0 / factor)
        };
        close(factor_fraction(1, factor).unwrap(), expected, 3e-15);
    }
    assert_eq!(
        absorbed_fraction(5, -1.0, 1.0, 1.0).unwrap_err(),
        KremserError::InvalidFlow
    );
    assert_eq!(
        absorbed_fraction(5, 1.0, 1.0, f64::NAN).unwrap_err(),
        KremserError::InvalidEquilibriumRatio
    );
}

#[test]
fn kremser_100000_flow_cases_obey_bounds_and_solvent_monotonicity() {
    let mut state = 7_u64;
    let mut next = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        state >> 16
    };
    for _ in 0..100_000 {
        let liquid = (next() % 1_000_000 + 1) as f64 / 128.0;
        let vapor = (next() % 1_000_000 + 1) as f64 / 256.0;
        let k = (next() % 1_000_000 + 1) as f64 / 512.0;
        let stages = (next() % 128) as u16;
        let fraction = absorbed_fraction(stages, liquid, vapor, k).unwrap();
        let more_solvent = absorbed_fraction(stages, liquid * 1.001, vapor, k).unwrap();
        assert!(fraction.is_finite() && (0.0..=1.0).contains(&fraction));
        assert!(more_solvent.is_finite() && (0.0..=1.0).contains(&more_solvent));
        assert!(more_solvent + 2e-15 >= fraction);
    }
}

#[test]
fn orc_17_binary_fug_and_reflux_multiple() {
    let design = design_column(&binary(), keys(), 1.65, options()).unwrap();
    close(design.minimum_stages, 6.426_866_226_495_532, 1e-12);
    close(design.minimum_reflux, 1.1, 1e-12);
    close(design.underwood.theta, 10.0 / 7.0, 1e-13);
    close(design.required_stages, 12.603_405_578_563_443, 1e-10);
    assert_eq!(design.recoveries[0].distillate_fraction, 0.95);
    assert_eq!(design.recoveries[1].distillate_fraction, 0.05);
    close(design.underwood.distillate_mole_fraction, 0.5, 1e-15);
    assert!(design.underwood.theta > 1.0 && design.underwood.theta < 2.5);
    assert!(design.underwood.iterations <= 64);
    assert!(design.underwood.relative_bracket_width <= 1e-14);
    let multiplier = design_column_at_reflux_multiple(&binary(), keys(), 1.5, options()).unwrap();
    close(multiplier.reflux_ratio, 1.65, 2e-12);
    close(multiplier.required_stages, design.required_stages, 1e-10);
}

#[test]
fn underwood_feed_quality_uses_the_correct_key_interval() {
    let saturated_liquid = design_column(&binary(), keys(), 3.0, options()).unwrap();
    let saturated_vapor = design_column(
        &binary(),
        keys(),
        3.0,
        UnderwoodOptions {
            feed_liquid_fraction: 0.0,
            ..options()
        },
    )
    .unwrap();
    close(saturated_vapor.underwood.theta, 1.75, 1e-13);
    close(saturated_vapor.minimum_reflux, 2.1, 1e-12);
    assert!(saturated_vapor.required_stages > saturated_liquid.required_stages);
    let mixed = design_column(
        &binary(),
        keys(),
        3.0,
        UnderwoodOptions {
            feed_liquid_fraction: 0.5,
            ..options()
        },
    )
    .unwrap();
    assert!(mixed.underwood.theta > saturated_liquid.underwood.theta);
    assert!(mixed.underwood.theta < saturated_vapor.underwood.theta);
    assert_eq!(
        design_column(
            &binary(),
            keys(),
            3.0,
            UnderwoodOptions {
                feed_liquid_fraction: 1.01,
                ..options()
            }
        )
        .unwrap_err(),
        FugError::InvalidFeedQuality
    );
}

#[test]
fn fenske_nonkey_distribution_and_extreme_log_odds() {
    let feed: Vec<_> = [0.5, 1.0, 2.0, 4.0]
        .iter()
        .enumerate()
        .map(|(i, alpha)| FugFeed {
            component: ComponentIx(i as u32),
            amount_nmol: 100,
            relative_volatility: *alpha,
        })
        .collect();
    let recovery = fenske_recoveries(&feed, ComponentIx(1), 0.2, 2.0).unwrap();
    for (actual, expected) in recovery.iter().zip([1.0 / 17.0, 0.2, 0.5, 0.8]) {
        close(actual.distillate_fraction, expected, 3e-15);
    }
    let extreme: Vec<_> = [1e-300, 1.0, 1e300]
        .iter()
        .enumerate()
        .map(|(i, alpha)| FugFeed {
            component: ComponentIx(i as u32),
            amount_nmol: 100,
            relative_volatility: *alpha,
        })
        .collect();
    let recovery = fenske_recoveries(&extreme, ComponentIx(1), 0.5, 1e6).unwrap();
    assert_eq!(
        recovery
            .iter()
            .map(|row| row.distillate_fraction)
            .collect::<Vec<_>>(),
        vec![0.0, 0.5, 1.0]
    );
    let no_separation = fenske_recoveries(&extreme, ComponentIx(1), 0.2, 0.0).unwrap();
    assert!(
        no_separation
            .iter()
            .all(|row| row.distillate_fraction == 0.2)
    );
}

#[test]
fn nonadjacent_occupied_keys_refuse_an_extra_underwood_pole() {
    let mut feed = binary();
    feed.push(FugFeed {
        component: ComponentIx(2),
        amount_nmol: 1,
        relative_volatility: 1.5,
    });
    assert_eq!(
        design_column(&feed, keys(), 3.0, options()).unwrap_err(),
        FugError::NonAdjacentKeys(ComponentIx(2))
    );
    // An unoccupied intermediate component contributes no pole.
    feed[2].amount_nmol = 0;
    let design = design_column(&feed, keys(), 1.65, options()).unwrap();
    close(design.minimum_reflux, 1.1, 1e-12);
}

#[test]
fn underwood_is_invariant_to_volatility_and_mole_amount_scales() {
    for alpha_scale in [1e-200, 1.0, 1e200] {
        let mut feed = binary();
        for row in &mut feed {
            row.relative_volatility *= alpha_scale;
            row.amount_nmol *= 1_000_000_000;
        }
        let design = design_column(&feed, keys(), 1.65, options()).unwrap();
        close(design.underwood.theta / alpha_scale, 10.0 / 7.0, 1e-12);
        close(design.minimum_reflux, 1.1, 1e-12);
        close(design.required_stages, 12.603_405_578_563_443, 1e-10);
    }
}

#[test]
fn underwood_respects_exact_caller_budget_and_resolution() {
    for budget in [0, 1, 8] {
        let error = design_column(
            &binary(),
            keys(),
            1.65,
            UnderwoodOptions {
                iteration_budget: budget,
                ..options()
            },
        )
        .unwrap_err();
        assert_eq!(error, FugError::IterationBudget);
        assert_eq!(error.refusal_code(), Some(107));
    }
    let design = design_column(
        &binary(),
        keys(),
        1.65,
        UnderwoodOptions {
            root_tolerance: 0.01,
            iteration_budget: 8,
            ..options()
        },
    )
    .unwrap();
    assert!(design.underwood.iterations <= 8);
    assert!(design.underwood.relative_bracket_width <= 0.01);

    let mut indistinguishable = binary();
    indistinguishable[0].relative_volatility = 1.0 + f64::EPSILON;
    let recovery = fenske_recoveries(&indistinguishable, ComponentIx(1), 0.05, 1.0).unwrap();
    assert_eq!(
        underwood_minimum_reflux(
            &indistinguishable,
            &recovery,
            ComponentIx(0),
            ComponentIx(1),
            options()
        )
        .unwrap_err(),
        FugError::ResolutionLimit
    );
}

#[test]
fn gilliland_reflux_response_roundtrip_and_near_pinch_stability() {
    let n_min = 6.426_866_226_495_532;
    let low = gilliland_required_stages(n_min, 1.1, 1.3).unwrap();
    let middle = gilliland_required_stages(n_min, 1.1, 1.65).unwrap();
    let high = gilliland_required_stages(n_min, 1.1, 10.0).unwrap();
    assert!(low > middle && middle > high && high > n_min);
    close(
        gilliland_effective_stages(middle, 1.1, 1.65).unwrap(),
        n_min,
        2e-14,
    );
    // Here Y rounds to 1.0; retaining exp(exponent) avoids division by 1-Y=0.
    let near_pinch = gilliland_required_stages(6.0, 1.0, 1.00001).unwrap();
    assert!(near_pinch.is_finite() && near_pinch > 1e18);
    close(
        gilliland_effective_stages(near_pinch, 1.0, 1.00001).unwrap(),
        6.0,
        3e-14,
    );
    close(
        gilliland_required_stages(n_min, 1.1, f64::MAX).unwrap(),
        n_min,
        1e-14,
    );
    assert_eq!(
        gilliland_required_stages(n_min, 1.1, 1.1).unwrap_err(),
        FugError::InfeasibleReflux
    );
    assert_eq!(
        gilliland_required_stages(n_min, 1.1, 1.0)
            .unwrap_err()
            .refusal_code(),
        Some(110)
    );
    assert_eq!(
        gilliland_effective_stages(0.0, 1.1, 1.65).unwrap_err(),
        FugError::InsufficientStages
    );
}

#[test]
fn fug_rejects_empty_ill_defined_or_unbounded_inputs() {
    assert_eq!(
        fenske_minimum_stages(1.0, 0.05, 2.5).unwrap_err(),
        FugError::InvalidRecoverySpecification
    );
    assert_eq!(
        fenske_minimum_stages(0.95, 0.0, 2.5).unwrap_err(),
        FugError::InvalidRecoverySpecification
    );
    assert_eq!(
        fenske_minimum_stages(0.95, 0.05, 1.0).unwrap_err(),
        FugError::InvalidKeyOrder
    );
    let mut feed = binary();
    feed[0].amount_nmol = 0;
    assert_eq!(
        design_column(&feed, keys(), 1.65, options()).unwrap_err(),
        FugError::EmptyKey(ComponentIx(0))
    );
    feed[1].amount_nmol = 0;
    assert_eq!(
        design_column(&feed, keys(), 1.65, options()).unwrap_err(),
        FugError::NoFlow
    );
    let mut feed = binary();
    feed[0].amount_nmol = u64::MAX;
    assert_eq!(
        design_column(&feed, keys(), 1.65, options()).unwrap_err(),
        FugError::AmountOverflow
    );
    let mut feed = binary();
    feed[0].relative_volatility = f64::INFINITY;
    assert_eq!(
        design_column(&feed, keys(), 1.65, options()).unwrap_err(),
        FugError::InvalidVolatility(ComponentIx(0))
    );
    let mut feed = binary();
    feed.swap(0, 1);
    assert_eq!(
        design_column(&feed, keys(), 1.65, options()).unwrap_err(),
        FugError::UnorderedComponents
    );
}

#[test]
fn underwood_zero_reflux_bound_is_reported_without_negative_operating_reflux() {
    let weak = KeyRecoverySpec {
        light_to_distillate: 0.55,
        heavy_to_distillate: 0.45,
        ..keys()
    };
    let design = design_column(&binary(), weak, 0.2, options()).unwrap();
    assert_eq!(design.minimum_reflux, 0.0);
    assert!(design.underwood.unconstrained_minimum_reflux < 0.0);
    assert!(design.required_stages.is_finite());
    assert_eq!(
        design_column_at_reflux_multiple(&binary(), weak, 1.5, options()).unwrap_err(),
        FugError::InfeasibleReflux
    );
}
