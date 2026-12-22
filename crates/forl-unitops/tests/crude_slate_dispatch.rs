//! The order of two actual tank receipts changes the crude available to distill.
#[allow(dead_code)]
#[path = "../examples/crude_slate_dispatch.rs"]
mod dispatch;

use dispatch::{FG_PER_KG, Order, run};
use forl_assay::compat::{CompatVerdict, Fraction};

#[test]
fn light_first_refuses_heavy_ingress_while_heavy_first_distills_both_lots() {
    let light_first = run(Order::LightFirst).unwrap();
    let heavy_first = run(Order::HeavyFirst).unwrap();
    for result in [&light_first, &heavy_first] {
        assert_eq!(result.arrivals.len(), 2);
        assert_eq!(result.arrivals[0].opening_fg, 0);
        assert!(result.arrivals[0].receipt.is_some());
        assert_eq!(result.arrivals[1].opening_fg, result.arrivals[0].closing_fg);
        assert_eq!(result.withdrawn_fg as u128, result.arrivals[1].closing_fg);
        assert_eq!(result.draw_fg.iter().sum::<i128>(), result.withdrawn_fg);
    }
    let refused = &light_first.arrivals[1];
    assert_eq!(refused.grade, "heavy");
    assert!(refused.receipt.is_none());
    assert_eq!(refused.opening_fg, refused.closing_fg);
    assert_eq!(refused.assessment.worst(), CompatVerdict::Incompatible);
    assert_eq!(
        refused.assessment.closing().verdict,
        CompatVerdict::Compatible
    );
    let span = refused.assessment.incompatible_span().unwrap();
    assert_eq!(
        span.start,
        Fraction {
            numerator: 0,
            denominator: 1
        }
    );
    assert_eq!(
        span.end,
        Fraction {
            numerator: 3,
            denominator: 56
        }
    );
    let accepted = &heavy_first.arrivals[1];
    assert_eq!(accepted.grade, "light");
    assert!(accepted.receipt.is_some());
    assert_eq!(accepted.assessment.worst(), CompatVerdict::Compatible);
    assert!(accepted.assessment.incompatible_span().is_none());
    assert_eq!(light_first.withdrawn_fg, 21_000 * FG_PER_KG);
    assert_eq!(heavy_first.withdrawn_fg, 119_000 * FG_PER_KG);
    // The 250 °C cap retains the heavy lot's 250–300 °C measured oil and
    // both undifferentiated residues. Every quantity below is an exact mass.
    assert_eq!(
        light_first.draw_fg,
        [0, 4_200, 0, 5_250, 6_300, 5_250, 0].map(|kg| kg * FG_PER_KG)
    );
    assert_eq!(
        heavy_first.draw_fg,
        [0, 4_200, 0, 5_250, 25_900, 83_650, 0].map(|kg| kg * FG_PER_KG)
    );
}
