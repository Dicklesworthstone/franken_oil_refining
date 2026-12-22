#![allow(
    clippy::excessive_precision,
    reason = "the reference values keep every digit of their source"
)]

use forl_types::{C1Float, Encoder, SimDurationNs};
use forl_unitops::fouling::{FoulingCard, FoulingConditions, FoulingError, FoulingForm};

fn conditions() -> FoulingConditions {
    FoulingConditions {
        reynolds: 4000.0,
        prandtl: 4.0,
        bulk_temperature_k: 400.0,
        wall_temperature_k: 600.0,
        wall_shear_pa: 3.2,
        compatibility_multiplier: 1.25,
    }
}

fn card(form: FoulingForm) -> FoulingCard {
    FoulingCard::new(form, 2e-7, 10_000.0, 1e-15, 0.0, 1e-6).unwrap()
}

fn relative(actual: f64, expected: f64) {
    assert!(
        (actual / expected - 1.0).abs() < 3e-14,
        "{actual} versus {expected}"
    );
}

#[test]
fn each_form_obeys_its_card_exponents_temperature_and_removal_law() {
    // Synthetic parameters, independently evaluated with 65-digit Decimal
    // arithmetic from the three formulas in §16.4, using R=8.31446261815324.
    for (form, temperature, deposition, removal, net) in [
        (
            FoulingForm::EbertPanchal1997 { beta: -0.4 },
            510.0,
            8.5689455330598137e-10,
            3.2e-15,
            8.5689135330598137e-10,
        ),
        (
            FoulingForm::Panchal1999 {
                re_exp: -0.66,
                pr_exp: -0.33,
            },
            510.0,
            6.27641985281595e-11,
            3.2e-15,
            6.27609985281595e-11,
        ),
        (
            FoulingForm::Polley2002 {
                re_exp: -0.8,
                pr_exp: -0.33,
                removal_re_exp: 0.8,
            },
            600.0,
            2.7993157208040569e-11,
            7.614615754863514e-13,
            2.7231695632554218e-11,
        ),
        (
            FoulingForm::Polley2002 {
                re_exp: -0.66,
                pr_exp: -0.4,
                removal_re_exp: 0.6,
            },
            600.0,
            8.113272867576275e-11,
            1.4495593273553911e-13,
            8.098777274302721e-11,
        ),
    ] {
        let c = card(form);
        let rate = c.rates(&conditions()).unwrap();
        assert_eq!(rate.evaluation_temperature_k, temperature);
        relative(rate.deposition_m2_k_per_w_s, deposition);
        relative(rate.removal_m2_k_per_w_s, removal);
        relative(rate.net_m2_k_per_w_s, net);
    }
    let base = card(FoulingForm::EbertPanchal1997 { beta: -0.4 });
    let initial = base.rates(&conditions()).unwrap();
    let mut changed = conditions();
    changed.prandtl = 40.0;
    assert_eq!(base.rates(&changed).unwrap(), initial);
    changed.compatibility_multiplier *= 2.0;
    let doubled = base.rates(&changed).unwrap();
    relative(
        doubled.deposition_m2_k_per_w_s,
        2.0 * initial.deposition_m2_k_per_w_s,
    );
    assert_eq!(doubled.removal_m2_k_per_w_s, initial.removal_m2_k_per_w_s);
}

#[test]
fn threshold_temperature_and_shear_have_the_required_signs() {
    // E=R * 500 K * ln(2), so at 500 K alpha=2 and gamma*tau=1 balance.
    let c = FoulingCard::new(
        FoulingForm::EbertPanchal1997 { beta: 0.0 },
        2.0,
        2881.573160821989,
        1.0,
        0.0,
        0.0,
    )
    .unwrap();
    let mut input = conditions();
    input.compatibility_multiplier = 1.0;
    input.wall_shear_pa = 1.0;
    input.wall_temperature_k = 500.0;
    input.bulk_temperature_k = 500.0;
    assert!(c.rates(&input).unwrap().net_m2_k_per_w_s.abs() < 1e-14);
    input.wall_temperature_k = 600.0;
    assert!(c.rates(&input).unwrap().net_m2_k_per_w_s > 0.0);
    input.wall_temperature_k = 400.0;
    assert!(c.rates(&input).unwrap().net_m2_k_per_w_s < 0.0);
    input.wall_shear_pa = 0.0;
    assert!(c.rates(&input).unwrap().net_m2_k_per_w_s > 0.0);
    let neutral = FoulingCard::new(
        FoulingForm::EbertPanchal1997 { beta: 0.0 },
        1.0,
        0.0,
        1.0,
        3e-6,
        3e-6,
    )
    .unwrap();
    let mut state = neutral.state(3e-6).unwrap();
    input.wall_shear_pa = 1.0;
    let step = neutral
        .advance(&mut state, &input, SimDurationNs(86_400_000_000_000))
        .unwrap();
    assert_eq!(step.rates.net_m2_k_per_w_s, 0.0);
    assert_eq!(step.after_m2_k_per_w, 3e-6);
    assert!(!step.projected_to_floor);
}

#[test]
fn clean_floor_survives_ten_years_and_negative_rates_reduce_fouled_stock() {
    let clean = 3e-6;
    let c = FoulingCard::new(
        FoulingForm::EbertPanchal1997 { beta: 0.0 },
        0.0,
        0.0,
        1e-5 / 86_400.0,
        clean,
        clean * 2.0,
    )
    .unwrap();
    let mut input = conditions();
    input.wall_shear_pa = 1.0;
    let day = SimDurationNs(86_400_000_000_000);
    let mut state = c.state(clean).unwrap();
    for _ in 0..3650 {
        let step = c.advance(&mut state, &input, day).unwrap();
        assert_eq!(step.after_m2_k_per_w, clean);
        assert!(step.projected_to_floor);
    }
    let mut dirty = c.state(100e-6).unwrap();
    let step = c.advance(&mut dirty, &input, day).unwrap();
    relative(step.after_m2_k_per_w, 90e-6);
    assert!(!step.projected_to_floor);
    let step = c
        .advance(&mut dirty, &input, SimDurationNs(day.0 * 10))
        .unwrap();
    assert_eq!(step.after_m2_k_per_w, clean);
    assert!(step.projected_to_floor);
    c.clean(&mut dirty).unwrap();
    assert_eq!(dirty.resistance_m2_k_per_w(), clean * 2.0);
    c.replace(&mut dirty).unwrap();
    assert_eq!(dirty.resistance_m2_k_per_w(), clean);
}

#[test]
fn positive_rate_grows_and_refused_updates_are_atomic() {
    let c = card(FoulingForm::Panchal1999 {
        re_exp: -0.66,
        pr_exp: -0.33,
    });
    let mut state = c.state(2e-6).unwrap();
    let step = c
        .advance(&mut state, &conditions(), SimDurationNs(5_000_000_000))
        .unwrap();
    relative(
        step.after_m2_k_per_w,
        step.before_m2_k_per_w + step.rates.net_m2_k_per_w_s * 5.0,
    );
    let before = state;
    let mut invalid = conditions();
    invalid.wall_temperature_k = f64::NAN;
    assert_eq!(
        c.advance(&mut state, &invalid, SimDurationNs(1)),
        Err(FoulingError::InvalidConditions)
    );
    assert_eq!(state, before);
    assert_eq!(
        c.advance(&mut state, &conditions(), SimDurationNs(-1)),
        Err(FoulingError::NegativeInterval)
    );
    assert_eq!(state, before);
    let other = card(FoulingForm::Panchal1999 {
        re_exp: -0.8,
        pr_exp: -0.33,
    });
    assert_ne!(other.digest(), c.digest());
    assert_eq!(other.clean(&mut state), Err(FoulingError::DifferentCard));
    assert_eq!(state, before);
    assert!(matches!(
        c.state(-1.0),
        Err(FoulingError::InvalidResistance)
    ));
}

fn encoded_card(form: &str, exponents: &[f64]) -> Vec<u8> {
    let mut declared = Encoder::new();
    declared.field(form.as_bytes());
    for &value in exponents {
        C1Float::new(value).encode(&mut declared);
    }
    let mut body = Encoder::new();
    body.field(&declared.into_bytes());
    for value in [2e-7, 10_000.0, 1e-15, 0.0, 1e-6] {
        C1Float::new(value).encode(&mut body);
    }
    body.into_bytes()
}

#[test]
fn card_identity_covers_the_declared_form_and_every_exponent() {
    for (name, exponents, form) in [
        (
            "EbertPanchal1997",
            vec![-0.4],
            FoulingForm::EbertPanchal1997 { beta: -0.4 },
        ),
        (
            "Panchal1999",
            vec![-0.66, -0.33],
            FoulingForm::Panchal1999 {
                re_exp: -0.66,
                pr_exp: -0.33,
            },
        ),
        (
            "Polley2002",
            vec![-0.8, -0.33, 0.8],
            FoulingForm::Polley2002 {
                re_exp: -0.8,
                pr_exp: -0.33,
                removal_re_exp: 0.8,
            },
        ),
    ] {
        let expected = encoded_card(name, &exponents);
        let c = card(form);
        assert_eq!(c.encode(), expected);
        let restored = FoulingCard::decode(&expected).unwrap();
        assert_eq!(restored.form(), form);
        assert_eq!(restored.digest(), c.digest());
        assert_eq!(restored.rates(&conditions()), c.rates(&conditions()));
    }
    for bytes in [
        encoded_card("", &[]),
        encoded_card("EbertPanchal1997", &[-0.4, -0.33]),
        encoded_card("Panchal1999", &[f64::NAN, -0.33]),
    ] {
        assert_eq!(
            FoulingCard::decode(&bytes).unwrap_err().refusal_code(),
            Some(902)
        );
    }
}

#[test]
fn unrepresentable_growth_is_refused_but_arbitrarily_strong_removal_hits_the_floor() {
    let form = FoulingForm::EbertPanchal1997 { beta: 0.0 };
    let overflow = FoulingCard::new(form, f64::MAX, 0.0, 0.0, 0.0, 0.0).unwrap();
    let mut state = overflow.state(1.0).unwrap();
    let before = state;
    let mut input = conditions();
    input.compatibility_multiplier = 2.0;
    assert_eq!(
        overflow.advance(&mut state, &input, SimDurationNs(1_000_000_000)),
        Err(FoulingError::NumericalRange)
    );
    assert_eq!(state, before);
    let removal = FoulingCard::new(form, 0.0, 0.0, f64::MAX, 0.0, 0.0).unwrap();
    let mut dirty = removal.state(1.0).unwrap();
    input.wall_shear_pa = 1.0;
    removal
        .advance(&mut dirty, &input, SimDurationNs(i64::MAX))
        .unwrap();
    assert_eq!(dirty.resistance_m2_k_per_w(), 0.0);
}
