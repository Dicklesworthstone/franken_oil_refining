//! The fouling checks catch an integrator without a floor and a shear removal with the wrong sign.

use forl_types::SimDurationNs;
use forl_unitops::fouling::{FoulingCard, FoulingConditions, FoulingForm, FoulingRates};
use std::f64::consts::LN_2;

const GAS_CONSTANT_J_PER_MOL_K: f64 = 8.314_462_618_153_24;
const THRESHOLD_K: f64 = 500.0;
const REYNOLDS: f64 = 4000.0;
const PRANDTL: f64 = 4.0;

/// Bulk and wall share the temperature, so that film and wall forms see the same one.
fn conditions(kelvin: f64) -> FoulingConditions {
    FoulingConditions {
        reynolds: REYNOLDS,
        prandtl: PRANDTL,
        bulk_temperature_k: kelvin,
        wall_temperature_k: kelvin,
        wall_shear_pa: 1.0,
        compatibility_multiplier: 1.0,
    }
}

/// A card whose removal is `removal` at these conditions, and whose deposition is 2 `removal` times
/// 2^(-500 K / T): the two balance at 500 K.
fn balanced_at_the_threshold(form: FoulingForm, removal: f64, clean: f64) -> FoulingCard {
    let (powers, gamma) = match form {
        FoulingForm::EbertPanchal1997 { beta } => (REYNOLDS.powf(beta), removal),
        FoulingForm::Panchal1999 { re_exp, pr_exp } => {
            (REYNOLDS.powf(re_exp) * PRANDTL.powf(pr_exp), removal)
        }
        FoulingForm::Polley2002 {
            re_exp,
            pr_exp,
            removal_re_exp,
        } => (
            REYNOLDS.powf(re_exp) * PRANDTL.powf(pr_exp),
            removal / REYNOLDS.powf(removal_re_exp),
        ),
    };
    let activation = GAS_CONSTANT_J_PER_MOL_K * THRESHOLD_K * LN_2;
    FoulingCard::new(
        form,
        2.0 * removal / powers,
        activation,
        gamma,
        clean,
        clean,
    )
    .unwrap()
}

fn forms() -> [FoulingForm; 3] {
    [
        FoulingForm::EbertPanchal1997 { beta: -0.88 },
        FoulingForm::Panchal1999 {
            re_exp: -0.66,
            pr_exp: -0.33,
        },
        FoulingForm::Polley2002 {
            re_exp: -0.8,
            pr_exp: -0.33,
            removal_re_exp: 0.8,
        },
    ]
}

/// The threshold case for a removal of 1: no net rate at 500 K, growth above and cleaning below. It names what fails.
fn threshold_faults(net: impl Fn(f64) -> f64) -> Vec<&'static str> {
    let mut faults = Vec::new();
    if net(THRESHOLD_K).abs() > 1e-11 {
        faults.push("root");
    }
    // 2 * 2^(-500/600) - 1 = 2^(1/6) - 1 and 2 * 2^(-500/400) - 1 = 2^(-1/4) - 1.
    if (net(600.0) - (2f64.powf(1.0 / 6.0) - 1.0)).abs() > 1e-11 {
        faults.push("above");
    }
    if (net(400.0) - (2f64.powf(-0.25) - 1.0)).abs() > 1e-11 {
        faults.push("below");
    }
    faults
}

#[test]
fn a_shear_removal_with_the_wrong_sign_fails_the_threshold_case() {
    for form in forms() {
        let card = balanced_at_the_threshold(form, 1.0, 0.0);
        let rates = |kelvin| card.rates(&conditions(kelvin)).unwrap();
        assert_eq!(
            threshold_faults(|kelvin| rates(kelvin).net_m2_k_per_w_s),
            Vec::<&str>::new(),
            "{form:?}"
        );
        let wrong_sign = |kelvin| {
            let FoulingRates {
                deposition_m2_k_per_w_s,
                removal_m2_k_per_w_s,
                ..
            } = rates(kelvin);
            deposition_m2_k_per_w_s + removal_m2_k_per_w_s
        };
        assert_eq!(
            threshold_faults(wrong_sign),
            ["root", "above", "below"],
            "{form:?}"
        );
        // It would foul a tube that the shear really cleans.
        assert!(wrong_sign(400.0) > 0.0 && rates(400.0).net_m2_k_per_w_s < 0.0);
    }
}

/// Follow ten years in steps of a day. The answer is the first day on which the resistance is no longer the clean one,
/// the first day on which it is negative, and the last resistance.
fn ten_years(clean: f64, mut next: impl FnMut(f64) -> f64) -> (Option<u32>, Option<u32>, f64) {
    let (mut left_clean, mut negative) = (None, None);
    let mut resistance = clean;
    for day in 1..=3650 {
        resistance = next(resistance);
        if resistance != clean {
            left_clean = left_clean.or(Some(day));
        }
        if resistance < 0.0 {
            negative = negative.or(Some(day));
        }
    }
    (left_clean, negative, resistance)
}

#[test]
fn an_integrator_without_a_floor_makes_a_clean_exchanger_negative_within_two_days() {
    let day = SimDurationNs(86_400_000_000_000);
    let clean = 3e-6;
    let removed_per_day = 1e-5;
    for form in forms() {
        let card = balanced_at_the_threshold(form, removed_per_day / 86_400.0, clean);
        // 100 K below the threshold.
        let cold = conditions(400.0);
        let without_floor =
            |resistance: f64| resistance + card.rates(&cold).unwrap().net_m2_k_per_w_s * 86_400.0;
        let (left_clean, negative, last) = ten_years(clean, without_floor);
        assert_eq!(left_clean, Some(1), "{form:?}");
        // (1 - 2^(-1/4)) * 1e-5 = 1.591e-6 a day, and 3e-6 / 1.591e-6 = 1.89 days.
        assert_eq!(negative, Some(2), "{form:?}");
        // 3e-6 - 3650 * 1.591035847e-6 = -5.80428e-3.
        assert!((last + 5.804_28e-3).abs() < 1e-8, "{form:?}: {last}");

        let mut state = card.state(clean).unwrap();
        let with_floor = |resistance: f64| {
            assert_eq!(state.resistance_m2_k_per_w(), resistance);
            card.advance(&mut state, &cold, day)
                .unwrap()
                .after_m2_k_per_w
        };
        assert_eq!(
            ten_years(clean, with_floor),
            (None, None, clean),
            "{form:?}"
        );
    }
}
