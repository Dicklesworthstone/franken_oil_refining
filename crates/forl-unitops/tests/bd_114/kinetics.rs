#![allow(
    clippy::excessive_precision,
    reason = "the reference values keep every digit of their source"
)]

use super::*;

#[test]
fn nth_order_toy_activity_loss_and_wabt_compensation() {
    let mut c = coefficients();
    c.order = 1.5;
    // From the independently integrated law:
    // 2*(10^(-1/2) - 10000^(-1/2)).
    c.rate_at_reference = 0.612455532033675866399778708886543706;
    let k = HdsKinetics::new(c, domain()).unwrap();
    near(
        k.evaluate(10_000.0, 0.0, conditions())
            .unwrap()
            .outlet_sulfur_ppmw,
        10.0,
        2e-12,
    );
    let mut aged = conditions();
    aged.activity = 0.9;
    near(
        k.evaluate(10_000.0, 0.0, aged).unwrap().outlet_sulfur_ppmw,
        12.25937753819105,
        2e-11,
    );
    // Independently solved T2 = 1/(1/T1 - ln(1/0.9)/(E/R)).
    aged.temperature_k = 626.5704487220428;
    near(
        k.evaluate(10_000.0, 0.0, aged).unwrap().outlet_sulfur_ppmw,
        10.0,
        2e-11,
    );
    near(aged.temperature_k - 623.15, 3.4204487220428, 1e-10);
}

#[test]
fn first_order_limit_and_second_order_have_independent_known_answers() {
    let mut c = coefficients();
    c.rate_at_reference = 1.0;
    let first = HdsKinetics::new(c, domain()).unwrap();
    near(
        first
            .evaluate(10_000.0, 0.0, conditions())
            .unwrap()
            .outlet_sulfur_ppmw,
        3678.794411714423215955237701614608674,
        2e-10,
    );
    c.order = f64::from_bits(1.0f64.to_bits() + 1);
    let adjacent = HdsKinetics::new(c, domain()).unwrap();
    near(
        adjacent
            .evaluate(10_000.0, 0.0, conditions())
            .unwrap()
            .outlet_sulfur_ppmw,
        3678.794411714423215955237701614608674,
        3e-10,
    );
    c.order = 2.0;
    c.rate_at_reference = 0.001;
    near(
        HdsKinetics::new(c, domain())
            .unwrap()
            .evaluate(10_000.0, 0.0, conditions())
            .unwrap()
            .outlet_sulfur_ppmw,
        909.090909090909090909090909090909091,
        2e-10,
    );
}

#[test]
fn severity_space_velocity_pressure_activity_and_refractory_move_the_rate() {
    let mut c = coefficients();
    c.order = 1.7;
    c.rate_at_reference = 0.02;
    c.refractory_inhibition = 8.0;
    let k = HdsKinetics::new(c, domain()).unwrap();
    let evaluate = |op, hard| k.evaluate(5_000.0, hard, op).unwrap().outlet_sulfur_ppmw;
    let base = evaluate(conditions(), 0.2);
    let mut op = conditions();
    op.temperature_k += 10.0;
    assert!(evaluate(op, 0.2) < base);
    op = conditions();
    op.lhsv_per_hour *= 2.0;
    assert!(evaluate(op, 0.2) > base);
    op = conditions();
    op.hydrogen_partial_pressure_pa *= 2.0;
    assert!(evaluate(op, 0.2) < base);
    op = conditions();
    op.activity = 0.5;
    assert!(evaluate(op, 0.2) > base);
    assert!(evaluate(conditions(), 0.8) > base);
}

#[test]
fn kinetic_domains_and_nonfinite_coefficients_fail_closed() {
    let mut c = coefficients();
    for bad in [f64::NAN, f64::INFINITY, -1.0] {
        c.rate_at_reference = bad;
        assert_eq!(
            HdsKinetics::new(c, domain()).unwrap_err(),
            HdsKineticError::InvalidCard
        );
    }
    c = coefficients();
    c.order = 0.9;
    assert!(HdsKinetics::new(c, domain()).is_err());
    let k = HdsKinetics::new(coefficients(), domain()).unwrap();
    for bad in [f64::NAN, f64::INFINITY, 549.99, 700.01] {
        let mut op = conditions();
        op.temperature_k = bad;
        assert_eq!(
            k.evaluate(1000.0, 0.1, op).unwrap_err(),
            HdsKineticError::OutsideDomain
        );
    }
    for bad in [-0.1, 1.0001, f64::NAN] {
        assert_eq!(
            k.evaluate(1000.0, bad, conditions()).unwrap_err(),
            HdsKineticError::OutsideDomain
        );
    }
    assert!(k.evaluate(0.0, 0.1, conditions()).is_err());
    let mut op = conditions();
    op.activity = 1.001;
    assert!(k.evaluate(1000.0, 0.0, op).is_err());
    op = conditions();
    op.lhsv_per_hour = 0.0;
    assert!(k.evaluate(1000.0, 0.0, op).is_err());
    op = conditions();
    op.hydrogen_partial_pressure_pa = 0.0;
    assert!(k.evaluate(1000.0, 0.0, op).is_err());
}
