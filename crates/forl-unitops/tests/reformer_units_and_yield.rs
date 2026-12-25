//! Smith's constants need degrees Rankine, and the reformate yield rises with the feed's naphthenes and aromatics.

use forl_unitops::reformer::severity::{PnaComposition, ReformerL1Card, ReformerStepInput};
use forl_unitops::reformer::train::SmithRates;

/// Whether these rates meet the two constants of dehydrogenation that the plan pins at 900 °F: the equilibrium constant in
/// atm³ and the rate constant.
fn meets_the_pins(rates: SmithRates) -> [bool; 2] {
    let near = |found: f64, pinned: f64| (found / pinned - 1.0).abs() < 1e-4;
    [
        near(rates.aromatic_equilibrium, 2.1646e5),
        near(rates.dehydrogenation, 0.095_591),
    ]
}

#[test]
fn kelvin_in_place_of_rankine_misses_the_pinned_constants() {
    let rankine = 900.0 + 459.67;
    assert_eq!(
        meets_the_pins(SmithRates::at_rankine(rankine)),
        [true, true]
    );
    let mistaken = SmithRates::at_rankine(rankine / 1.8);
    assert_eq!(meets_the_pins(mistaken), [false, false]);
    // exp(46.15 - 46045 / 755.372) = 3.711e-7 and exp(23.21 - 34750 / 755.372) = 1.261e-10: no naphthene would react.
    assert!((mistaken.aromatic_equilibrium / 3.711e-7 - 1.0).abs() < 1e-3);
    assert!((mistaken.dehydrogenation / 1.261e-10 - 1.0).abs() < 1e-3);
}

/// A naphtha of this N + 2A. Half of what is no paraffin is naphthene, so N + 2A is 3/2 of that share.
fn naphtha(n_plus_2a: f64) -> PnaComposition {
    let ring = n_plus_2a / 1.5;
    PnaComposition {
        paraffins: 1.0 - ring,
        naphthenes: ring / 2.0,
        aromatics: ring / 2.0,
    }
}

#[test]
fn yield_and_hydrogen_rise_with_naphthenes_and_aromatics_at_every_severity() {
    let card = ReformerL1Card::default();
    for ron_target in [95.0, 100.0, 104.0] {
        for pressure_bar in [6.0, 20.0, 35.0] {
            let solve = |tenths: u8| {
                card.solve(&ReformerStepInput {
                    feed_bbl_per_day: 30_000.0,
                    feed_pna: naphtha(f64::from(tenths) / 10.0),
                    feed_sulfur_ppmw: 0.10,
                    ron_target,
                    pressure_bar,
                    h2_hc_ratio: 4.0,
                    catalyst_activity: 0.95,
                    step_seconds: 1.0,
                    feed_c_umol: 2_491_000_000,
                    feed_h_umol: 5_034_000_000,
                })
                .unwrap()
            };
            for tenths in 3..12 {
                let (lean, rich) = (solve(tenths), solve(tenths + 1));
                let at = format!("RON {ron_target}, {pressure_bar} bar, N + 2A {tenths}/10");
                assert!(rich.c5_plus_mass_frac > lean.c5_plus_mass_frac, "{at}");
                assert!(rich.h2_scf_per_bbl > lean.h2_scf_per_bbl, "{at}");
                // The three figures for hydrogen are one amount. A barrel of feed in this step weighs 100.8 kg, and a cubic foot
                // of the gas 2.41 g.
                let feed_kg = (2_491.0 * 12.011 + 5_034.0 * 1.008) / 1e3;
                let made_kg = rich.h2_make_umol_h2 as f64 * 1e-6 * 2.016 / 1e3;
                let told_kg = rich.h2_scf_per_bbl * (30_000.0 / 86_400.0) * 2.4097e-3;
                assert!(
                    (told_kg / made_kg - 1.0).abs() < 1e-4,
                    "{at}: {told_kg} {made_kg}"
                );
                let parts = rich.c5_plus_mass_frac
                    + rich.lpg_gas_mass_frac
                    + rich.coke_mass_frac_of_feed
                    + made_kg / feed_kg;
                assert!((parts - 1.0).abs() < 1e-12, "{at}: {parts}");
                // The material moves at every step: more carbon in the reformate and more hydrogen made.
                assert!(rich.reformate.c > lean.reformate.c, "{at}");
                assert!(rich.h2_make_umol_h2 > lean.h2_make_umol_h2, "{at}");
            }
        }
    }
}
