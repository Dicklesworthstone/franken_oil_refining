//! A pumparound that takes more heat than the reflux holds is refused, where a careless kernel answers with an inverted cut.

use forl_stream::ComponentIx;
use forl_unitops::cdu::Draw;
use forl_unitops::draw::{DrawFeed, FittedDraw, fit_draw};
use forl_unitops::pumparound::{PumparoundCard, PumparoundError, VolatilityFeed};
use std::f64::consts::LN_2;

const REFLUX_KG_PER_HOUR: u64 = 1000;
const LATENT_HEAT_J_PER_KG: u64 = 1000;
const MAXIMUM_FI: f64 = 2.0;
const DRAW_KG_PER_HOUR: u64 = 1000;
/// This duty condenses all of the reflux.
const LARGEST_DUTY_J_PER_HOUR: u64 = 1_000_000;

fn card(iterations: u8) -> PumparoundCard {
    PumparoundCard::new(
        REFLUX_KG_PER_HOUR,
        LATENT_HEAT_J_PER_KG,
        MAXIMUM_FI,
        LN_2,
        0,
        iterations,
    )
    .unwrap()
}

/// A light and a heavy cut, 1000 kg/h of each.
fn feed() -> [VolatilityFeed; 2] {
    [(2, 4.0), (3, 0.25)].map(|(component, relative_volatility)| VolatilityFeed {
        component: ComponentIx(component),
        rate_kg_per_hour: 1000,
        relative_volatility,
    })
}

/// FI = 2 (1 - 2^(-L/D)).
fn index_of(reflux_kg_per_hour: f64) -> f64 {
    MAXIMUM_FI * (1.0 - (-LN_2 * reflux_kg_per_hour / DRAW_KG_PER_HOUR as f64).exp())
}

/// The planted kernel: it subtracts the duty and evaluates the curve wherever the reflux ends up.
fn careless_fit(duty_j_per_hour: u64) -> FittedDraw {
    let reflux = REFLUX_KG_PER_HOUR as f64 - duty_j_per_hour as f64 / LATENT_HEAT_J_PER_KG as f64;
    let index = index_of(reflux);
    let rows = feed().map(|bin| DrawFeed {
        component: bin.component,
        rate: bin.rate_kg_per_hour,
        odds_numerator: (bin.relative_volatility.powf(index) * 65_536.0).round() as u32,
        odds_denominator: 65_536,
    });
    fit_draw(Draw::Naphtha, &rows, DRAW_KG_PER_HOUR, 0, 40).unwrap()
}

/// Share of the light and of the heavy cut that is drawn.
fn drawn(fit: &FittedDraw) -> [f64; 2] {
    let share = |bin: usize| {
        let row = &fit.recoveries[bin];
        row.draw_weight as f64 / (row.draw_weight + row.bottoms_weight) as f64
    };
    [share(0), share(1)]
}

#[test]
fn negative_reflux_never_reaches_the_separation_curve() {
    // Inside the limit the planted kernel is as good as the real one: FI = 1 draws 4/5 of the light and 1/5 of the heavy.
    let real = card(40)
        .fit(Draw::Naphtha, &feed(), DRAW_KG_PER_HOUR, 0)
        .unwrap();
    for fit in [&real.draw, &careless_fit(0)] {
        let [light, heavy] = drawn(fit);
        assert!((light - 0.8).abs() < 1e-6 && (heavy - 0.2).abs() < 1e-6);
    }

    // Twice the largest duty leaves a reflux of -1000 kg/h: FI = 2 (1 - 2) = -2 and odds of 1/16 and 16.
    let excessive = 2 * LARGEST_DUTY_J_PER_HOUR;
    assert!((index_of(-1000.0) + 2.0).abs() < 1e-12);
    let inverted = careless_fit(excessive);
    let [light, heavy] = drawn(&inverted);
    assert!((light - 1.0 / 17.0).abs() < 1e-6 && (heavy - 16.0 / 17.0).abs() < 1e-6);
    // The planted draw still has the requested rate, so nothing but the check of the duty can stop it.
    assert_eq!(inverted.achieved_rate, DRAW_KG_PER_HOUR);

    for duty in [LARGEST_DUTY_J_PER_HOUR + 1, excessive, u64::MAX] {
        let error = card(40)
            .fit(Draw::Naphtha, &feed(), DRAW_KG_PER_HOUR, duty)
            .unwrap_err();
        assert_eq!(error, PumparoundError::DutyExceedsReflux);
        assert_eq!(error.refusal_code(), Some(110));
    }
}

#[test]
fn an_excessive_duty_is_refused_before_the_solve_begins() {
    // Without a single iteration any solve ends with 107. One joule more ends earlier, with 110.
    let no_solve = card(0);
    let code = |duty| {
        no_solve
            .fit(Draw::Naphtha, &feed(), DRAW_KG_PER_HOUR, duty)
            .unwrap_err()
            .refusal_code()
    };
    assert_eq!(code(LARGEST_DUTY_J_PER_HOUR), Some(107));
    assert_eq!(code(LARGEST_DUTY_J_PER_HOUR + 1), Some(110));
}
