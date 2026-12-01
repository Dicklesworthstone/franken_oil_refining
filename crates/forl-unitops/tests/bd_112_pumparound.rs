use forl_stream::ComponentIx;
use forl_unitops::cdu::Draw;
use forl_unitops::draw::DrawError;
use forl_unitops::pumparound::{PumparoundCard, PumparoundError, VolatilityFeed};

fn card(budget: u8) -> PumparoundCard {
    PumparoundCard::new(1000, 1000, 2.0, std::f64::consts::LN_2, 0, budget).unwrap()
}

fn feed() -> [VolatilityFeed; 2] {
    [
        VolatilityFeed {
            component: ComponentIx(2),
            rate_kg_per_hour: 1000,
            relative_volatility: 4.0,
        },
        VolatilityFeed {
            component: ComponentIx(3),
            rate_kg_per_hour: 1000,
            relative_volatility: 0.25,
        },
    ]
}

fn draw_rate(fit: &forl_unitops::pumparound::PumparoundDraw, bin: usize, feed_rate: u64) -> f64 {
    let row = &fit.draw.recoveries[bin];
    feed_rate as f64 * row.draw_weight as f64 / (row.draw_weight + row.bottoms_weight) as f64
}

#[test]
fn duty_reduces_selectivity_at_the_same_product_rate() {
    let card = card(40);
    let feed = feed();
    // L/D = 1, FI_max=2, kappa=ln(2) -> FI=1. Symmetric volatilities
    // make the fitted common intercept zero. Light recovery is 4/(1+4).
    let strong = card.fit(Draw::Naphtha, &feed, 1000, 0).unwrap();
    let middle = card.fit(Draw::Naphtha, &feed, 1000, 500_000).unwrap();
    let flat = card.fit(Draw::Naphtha, &feed, 1000, 1_000_000).unwrap();
    assert!((strong.fractionation_index.unwrap() - 1.0).abs() < 1e-14);
    assert_eq!(middle.internal_reflux_kg_per_hour, 500.0);
    assert_eq!(flat.fractionation_index, Some(0.0));
    assert!((draw_rate(&strong, 0, 1000) - 800.0).abs() < 0.00001);
    assert!((draw_rate(&strong, 1, 1000) - 200.0).abs() < 0.00001);
    assert!(draw_rate(&middle, 0, 1000) < draw_rate(&strong, 0, 1000));
    assert!(draw_rate(&middle, 0, 1000) > draw_rate(&flat, 0, 1000));
    assert_eq!(draw_rate(&flat, 0, 1000), 500.0);
    for fit in [strong, middle, flat] {
        assert_eq!(fit.draw.achieved_rate, 1000);
        assert!(fit.draw.iterations <= 40);
    }
}

#[test]
fn duty_is_checked_at_exact_endpoints_and_zero_feed_precedes_division() {
    let card = card(0);
    for requested in [0, 2000] {
        let endpoint = card
            .fit(Draw::Diesel, &feed(), requested, 1_000_000)
            .unwrap();
        assert_eq!(endpoint.fractionation_index, None);
        assert_eq!(endpoint.draw.iterations, 0);
        assert_eq!(endpoint.draw.achieved_rate, requested);
        let err = card
            .fit(Draw::Diesel, &feed(), requested, 1_000_001)
            .unwrap_err();
        assert_eq!(err, PumparoundError::DutyExceedsReflux);
        assert_eq!(err.refusal_code(), Some(110));
    }
    let empty = card.fit(Draw::Diesel, &[], 0, 0).unwrap();
    assert!(empty.no_flow);
    assert_eq!(empty.internal_reflux_kg_per_hour, 0.0);
    assert_eq!(empty.fractionation_index, None);
    assert_eq!(
        card.fit(Draw::Diesel, &[], 0, 1).unwrap_err(),
        PumparoundError::DutyWithNoFeed
    );
    assert_eq!(
        card.fit(Draw::Diesel, &[], 1, 0)
            .unwrap_err()
            .refusal_code(),
        Some(110)
    );
    assert_eq!(
        card.fit(Draw::Diesel, &feed(), 1000, 0)
            .unwrap_err()
            .refusal_code(),
        Some(107)
    );
}

#[test]
fn admission_and_odds_resolution_refusals_are_distinct_from_solve_exhaustion() {
    assert_eq!(
        PumparoundCard::new(1, 0, 1.0, 1.0, 0, 1).unwrap_err(),
        PumparoundError::InvalidCard
    );
    assert_eq!(
        PumparoundCard::new(1, 1, f64::NAN, 1.0, 0, 1).unwrap_err(),
        PumparoundError::InvalidCard
    );
    let mut bins = feed();
    bins[0].relative_volatility = 0.0;
    assert_eq!(
        card(40).fit(Draw::Naphtha, &bins, 1000, 0).unwrap_err(),
        PumparoundError::InvalidVolatility(ComponentIx(2))
    );
    bins[0].relative_volatility = 1e200;
    bins[1].relative_volatility = 1e-200;
    assert!(matches!(
        card(40).fit(Draw::Naphtha, &bins, 1000, 0),
        Err(PumparoundError::OddsOutOfRange(_))
    ));
    bins[0].rate_kg_per_hour = u64::MAX;
    assert_eq!(
        card(40).fit(Draw::Naphtha, &bins, 1000, 0).unwrap_err(),
        PumparoundError::Draw(DrawError::FeedRateOverflow)
    );
}

#[test]
fn over_duty_of_one_joule_above_the_float_exact_integer_range_is_infeasible() {
    let limit = (1 << 54) + 17;
    let card = PumparoundCard::new(limit, 1, 1.0, 1.0, 0, 32).unwrap();
    assert_eq!(
        card.fit(Draw::Naphtha, &feed(), 1000, limit + 1)
            .unwrap_err(),
        PumparoundError::DutyExceedsReflux
    );
    let in_box = card.fit(Draw::Naphtha, &feed(), 1000, limit - 1).unwrap();
    assert_eq!(in_box.internal_reflux_kg_per_hour, 1.0);
}
