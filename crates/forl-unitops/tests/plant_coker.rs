//! The delayed coker against four refineries of the University of Tulsa's coking project (Volk et al. 2002).
//!
//! The authors scaled their laboratory correlation with these refineries' yields, so agreement here shows that FORL
//! carries the published correlation, and how closely that correlation follows the plants it was scaled on. It is not a
//! forecast of a plant the correlation has never seen.
mod plant;

use forl_unitops::coker::{CokerYieldsWtPct, gary_handwerk_yields, volk_2002_yields};
use plant::plant;

const BAR_PER_PSI: f64 = 0.068_947_572_931_683_6;
const PRODUCTS: [&str; 3] = ["liquid", "coke", "gas"];

fn case(refinery: u8) -> String {
    format!("coker/tulsa-refinery-{refinery}")
}

/// Residue, heater outlet (K) and drum pressure (barg) behind the authors' own prediction. They print the residue only
/// through 1.6 times it, and the outlet through a drum temperature 100 °F lower.
fn operation(refinery: u8, psig: f64) -> [f64; 3] {
    let at = |quantity| plant(&case(refinery), quantity);
    let outlet_f = at("drum_temperature_100F_below_feed") + 100.0;
    [
        at("coke_gary_handwerk_is_1.6_times_residue") / 1.6,
        (outlet_f - 32.0) / 1.8 + 273.15,
        psig * BAR_PER_PSI,
    ]
}

fn products(y: CokerYieldsWtPct) -> [f64; 3] {
    [y.naphtha + y.gas_oil, y.coke, y.gas]
}

fn errors(refinery: u8, found: [f64; 3], against: &str) -> [f64; 3] {
    std::array::from_fn(|i| found[i] - plant(&case(refinery), &format!("{}{against}", PRODUCTS[i])))
}

/// Refinery and drum pressure in psig. Refinery 3 is printed as 35-50 psig; 40 gives the authors' prediction.
const IN_RANGE: [(u8, f64); 3] = [(1, 20.0), (2, 35.0), (3, 40.0)];

#[test]
fn the_correlation_returns_the_predictions_its_authors_print() {
    for (refinery, psig) in IN_RANGE {
        let printed = plant(&case(refinery), "drum_pressure");
        assert!(psig >= printed, "refinery {refinery}: {psig} psig");
        let [residue, outlet, drum] = operation(refinery, psig);
        let found = products(volk_2002_yields(residue, outlet, drum).unwrap());
        for (product, error) in PRODUCTS.iter().zip(errors(refinery, found, "_authors")) {
            assert!(
                error.abs() < 0.1,
                "refinery {refinery} {product}: {error:+.3}"
            );
        }
    }
}

#[test]
fn the_correlation_follows_the_refineries_and_the_planner_rule_does_not() {
    let mean = |yields: &dyn Fn([f64; 3]) -> CokerYieldsWtPct| {
        let mut sum = [0.0; 3];
        for (refinery, psig) in IN_RANGE {
            let error = errors(refinery, products(yields(operation(refinery, psig))), "");
            for i in 0..3 {
                sum[i] += error[i].abs() / IN_RANGE.len() as f64;
            }
        }
        sum
    };
    let truth = mean(&|[residue, outlet, drum]| volk_2002_yields(residue, outlet, drum).unwrap());
    let planner = mean(&|[residue, ..]| gary_handwerk_yields(residue).unwrap());
    println!("mean absolute error, wt% of feed ({PRODUCTS:?})");
    println!("  volk_2002_yields     {truth:.2?}");
    println!("  gary_handwerk_yields {planner:.2?}");
    assert!(truth.iter().all(|e| *e < 1.5), "{truth:?}");
    assert!(planner[0] > 5.0 && planner[1] > 5.0, "{planner:?}");
}

#[test]
fn a_refinery_outside_the_fitted_range_is_refused() {
    // Refinery 5 runs its drums at 50 to 55 psig. The data end at 40.
    let psig = plant(&case(5), "drum_pressure");
    let [_, outlet, drum] = operation(5, psig);
    let refusal = volk_2002_yields(16.25, outlet, drum).unwrap_err();
    assert_eq!(refusal.refusal_code(), Some(110));
    assert!(refusal.to_string().contains("drum pressure"), "{refusal}");
}

#[test]
fn the_products_add_up_everywhere_in_range() {
    use forl_unitops::coker::{VOLK_2002_CCR_WT_PCT, VOLK_2002_DRUM_BARG, VOLK_2002_OUTLET_K};
    let steps =
        |[low, high]: [f64; 2]| (0..=8).map(move |i| low + (high - low) * f64::from(i) / 8.0);
    for residue in steps(VOLK_2002_CCR_WT_PCT) {
        for outlet in steps(VOLK_2002_OUTLET_K) {
            for drum in steps(VOLK_2002_DRUM_BARG) {
                let y = volk_2002_yields(residue, outlet, drum).unwrap();
                let all = [y.coke, y.gas, y.naphtha, y.gas_oil];
                assert!(
                    all.iter().all(|x| *x > 0.0),
                    "{residue} {outlet} {drum}: {y:?}"
                );
                assert!((all.iter().sum::<f64>() - 100.0).abs() < 1e-12);
            }
        }
    }
}
