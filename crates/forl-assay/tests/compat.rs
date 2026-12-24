//! Independent arithmetic for the TOY examples in §§15.6 and 20.3.
use forl_assay::Digest32;
use forl_assay::compat::{
    CompatError, CompatMargin, CompatVerdict, Fraction, WieheCard, WieheMethod, WieheScreen,
};

fn id(tag: u8) -> Digest32 {
    Digest32::from_bytes([tag; 32])
}
fn card(tag: u8, sbn: u32, ins: u32, density: u64) -> WieheCard {
    WieheCard {
        revision: id(tag),
        evidence: id(tag + 10),
        method: WieheMethod::SyntheticFixture,
        density_fg_per_ul: density,
        sbn_milli: sbn * 1000,
        in_milli: ins * 1000,
    }
}

#[test]
fn same_bulk_properties_do_not_decide_compatibility() {
    let screen = WieheScreen::new(
        [
            card(1, 24, 0, 700),
            card(2, 62, 46, 900),
            card(3, 58, 28, 800),
        ],
        1400,
    )
    .unwrap();
    let mixed = screen
        .assess_fill(&[], &[(id(1), 35000), (id(2), 45000)])
        .unwrap();
    assert_eq!(
        mixed.closing().sbn_milli_times_ul,
        Fraction {
            numerator: 43_000 * 100,
            denominator: 1
        }
    );
    assert_eq!(
        mixed.closing().ideal_volume_ul,
        Fraction {
            numerator: 100,
            denominator: 1
        }
    );
    assert_eq!(mixed.closing().max_in_milli, 46_000);
    assert_eq!(mixed.worst(), CompatVerdict::Incompatible);
    assert_eq!(
        screen.admit_fill(&[], &[(id(3), 80000)]).unwrap().0.worst(),
        CompatVerdict::Compatible
    );
}

#[test]
fn twenty_percent_heavy_crossing_exposes_eleven_times_more_volume_after_light_first() {
    let screen = WieheScreen::new([card(1, 45, 20, 1), card(2, 95, 55, 1)], 1400).unwrap();
    // Use 1000 µL per plan volume unit to keep the exact 7.5 and 82.5 visible.
    let heavy_first = screen
        .assess_fill(&[(id(1), 30_000)], &[(id(2), 140_000)])
        .unwrap();
    let light_first = screen
        .assess_fill(&[(id(1), 330_000)], &[(id(2), 140_000)])
        .unwrap();
    assert_eq!(heavy_first.closing().verdict, CompatVerdict::Compatible);
    assert_eq!(light_first.closing().verdict, CompatVerdict::Marginal);
    for (report, exposed_ul) in [(heavy_first, 7_500), (light_first, 82_500)] {
        assert_eq!(report.worst(), CompatVerdict::Incompatible);
        let span = report.incompatible_span().unwrap();
        assert_eq!(
            span.start,
            Fraction {
                numerator: 0,
                denominator: 1
            }
        );
        assert_eq!(
            report.incoming_ul().numerator * span.end.numerator,
            exposed_ul * report.incoming_ul().denominator * span.end.denominator
        );
    }
}

#[test]
fn strict_equalities_distinguish_approached_limit_from_actual_crossing() {
    let screen = WieheScreen::new(
        [card(1, 40, 0, 1), card(2, 60, 40, 1), card(3, 20, 0, 1)],
        1000,
    )
    .unwrap();
    // The incoming heavy grade has IN=40. Every positive increment lifts the
    // combined SBN strictly above 40, so the open right-hand limit is safe.
    let safe = screen.admit_fill(&[(id(1), 1)], &[(id(2), 1)]).unwrap().0;
    assert_eq!(
        safe.opening().unwrap().margin,
        CompatMargin::NoPositiveInsolubilityThreshold
    );
    assert!(safe.incompatible_span().is_none());
    // One unit heavy plus one unit paraffinic ends at exactly 40, which fails.
    let equality = screen.assess_fill(&[(id(2), 1)], &[(id(3), 1)]).unwrap();
    let end = equality.incompatible_span().unwrap();
    assert_eq!(
        end.start,
        Fraction {
            numerator: 1,
            denominator: 1
        }
    );
    assert_eq!(end.end, end.start);
    assert_eq!(equality.worst(), CompatVerdict::Incompatible);
    let patent = WieheScreen::new([card(2, 60, 40, 1), card(3, 20, 0, 1)], 1400).unwrap();
    let at_margin = patent.assess_fill(&[(id(2), 9)], &[(id(3), 1)]).unwrap();
    assert_eq!(
        at_margin.closing().margin,
        CompatMargin::Ratio(Fraction {
            numerator: 7,
            denominator: 5
        })
    );
    assert_eq!(at_margin.worst(), CompatVerdict::Marginal);
}

#[test]
fn simultaneous_parts_combine_before_density_conversion_and_order_does_not_change_receipt() {
    let screen = WieheScreen::new([card(1, 60, 40, 3), card(2, 20, 0, 2)], 1000).unwrap();
    let combined = screen.assess_fill(&[], &[(id(1), 9), (id(2), 2)]).unwrap();
    let permuted = screen
        .assess_fill(&[], &[(id(2), 2), (id(1), 4), (id(1), 5)])
        .unwrap();
    assert_eq!(combined, permuted);
    assert_eq!(
        combined.closing().margin,
        CompatMargin::Ratio(Fraction {
            numerator: 5,
            denominator: 4
        })
    );
    assert_eq!(combined.worst(), CompatVerdict::Compatible);
    let sequential = screen.assess_fill(&[(id(2), 2)], &[(id(1), 9)]).unwrap();
    assert_eq!(sequential.closing(), combined.closing());
    assert_eq!(sequential.worst(), CompatVerdict::Incompatible);
}

#[test]
fn missing_cards_overflow_and_unsafe_paths_return_typed_errors() {
    let screen = WieheScreen::new([card(1, 0, 0, 2), card(2, 60, 40, 1)], 1000).unwrap();
    assert_eq!(
        screen.assess_fill(&[], &[(id(3), 1)]),
        Err(CompatError::UnknownCard(id(3)))
    );
    assert_eq!(
        screen.assess_fill(&[], &[(id(2), -1)]),
        Err(CompatError::NegativeMass(id(2)))
    );
    assert_eq!(screen.assess_fill(&[], &[]), Err(CompatError::EmptyFill));
    assert_eq!(
        screen.assess_fill(&[(id(2), i128::MAX)], &[(id(2), 1)]),
        Err(CompatError::Overflow)
    );
    let rejected = screen.admit_fill(&[], &[(id(1), 4)]);
    assert!(
        matches!(rejected, Err(CompatError::PathRefused(report)) if report.closing().margin == CompatMargin::ZeroOverZero)
    );
    assert!(matches!(
        WieheScreen::new([card(1, 10, 0, 1), card(1, 20, 0, 1)], 1000),
        Err(CompatError::DuplicateCard(_))
    ));
    assert!(matches!(
        WieheScreen::new([card(1, 10, 0, 0)], 1000),
        Err(CompatError::InvalidDensity(_))
    ));
}

#[test]
fn heterogeneous_fractional_volumes_preserve_real_crossings_and_positive_admission() {
    let screen = WieheScreen::new([card(1, 45, 20, 3), card(2, 95, 55, 7)], 1000).unwrap();
    // 1 fg of light = 1/3 µL. 4 fg of heavy = 4/7 µL. The incoming heavy
    // reaches equality at one quarter of the heel volume, i.e. 1/12 µL, or
    // precisely 7/48 of its total. No quantity is rounded to an integer µL.
    let report = screen.assess_fill(&[(id(1), 1)], &[(id(2), 4)]).unwrap();
    assert_eq!(
        report.opening().unwrap().ideal_volume_ul,
        Fraction {
            numerator: 1,
            denominator: 3
        }
    );
    assert_eq!(
        report.incoming_ul(),
        Fraction {
            numerator: 4,
            denominator: 7
        }
    );
    assert_eq!(
        report.closing().ideal_volume_ul,
        Fraction {
            numerator: 19,
            denominator: 21
        }
    );
    assert_eq!(
        report.closing().sbn_milli_times_ul,
        Fraction {
            numerator: 485_000,
            denominator: 7
        }
    );
    assert_eq!(
        report.incompatible_span().unwrap().end,
        Fraction {
            numerator: 7,
            denominator: 48
        }
    );
    assert_eq!(report.closing().verdict, CompatVerdict::Compatible);
    assert_eq!(
        report.closing().margin,
        CompatMargin::Ratio(Fraction {
            numerator: 291,
            denominator: 209
        })
    );
    let safe = screen.admit_fill(&[(id(2), 4)], &[(id(1), 1)]).unwrap().0;
    assert_eq!(safe.closing(), report.closing());
    assert!(safe.incompatible_span().is_none());
    let split = screen
        .assess_fill(&[(id(1), 1)], &[(id(2), 1), (id(2), 3)])
        .unwrap();
    assert_eq!(report, split);
}

#[test]
fn tiny_nonzero_arrivals_survive_and_large_margin_products_are_compared_exactly() {
    let large = WieheCard {
        revision: id(2),
        evidence: id(9),
        method: WieheMethod::SyntheticFixture,
        density_fg_per_ul: 1,
        sbn_milli: 2,
        in_milli: 1,
    };
    let screen = WieheScreen::new([card(1, 45, 20, u64::MAX), large], 1999).unwrap();
    let tiny = screen.assess_fill(&[], &[(id(1), 1)]).unwrap();
    assert_eq!(
        tiny.incoming_ul(),
        Fraction {
            numerator: 1,
            denominator: u128::from(u64::MAX)
        }
    );
    // Naive comparison of SBN·V * 1000 against IN·V * 1999 overflows.
    let at_large_scale = screen.admit_fill(&[], &[(id(2), i128::MAX)]).unwrap().0;
    assert_eq!(
        at_large_scale.closing().margin,
        CompatMargin::Ratio(Fraction {
            numerator: 2,
            denominator: 1
        })
    );
    let equality = WieheScreen::new([large], 2000)
        .unwrap()
        .assess_fill(&[], &[(id(2), i128::MAX)])
        .unwrap();
    assert_eq!(equality.closing().verdict, CompatVerdict::Marginal);
}

/// An oil without asphaltenes has no threshold, so there is no margin to state and nothing to divide by. One to one with an oil that has a threshold it
/// gets a margin: (40 + 60) / 2 / 40 = 5/4.
#[test]
fn an_oil_without_a_threshold_gets_its_margin_from_its_partner() {
    let screen = WieheScreen::new([card(1, 40, 0, 1), card(2, 60, 40, 1)], 1000).unwrap();
    let alone = screen.assess_fill(&[], &[(id(1), 5)]).unwrap();
    assert_eq!(
        alone.closing().margin,
        CompatMargin::NoPositiveInsolubilityThreshold
    );
    assert_eq!(alone.worst(), CompatVerdict::Compatible);
    let mixed = screen.assess_fill(&[], &[(id(1), 5), (id(2), 5)]).unwrap();
    assert_eq!(
        mixed.closing().margin,
        CompatMargin::Ratio(Fraction {
            numerator: 5,
            denominator: 4
        })
    );
    // No oil at all and an oil that nobody knows are answers of their own.
    assert_eq!(screen.assess_fill(&[], &[]), Err(CompatError::EmptyFill));
    assert_eq!(
        screen.assess_fill(&[], &[(id(3), 5)]),
        Err(CompatError::UnknownCard(id(3)))
    );
}

/// §15.6's pair: equal volumes of 24/0 and 62/46, and one oil of 58/28. Both have 31.50 API and 1.95 wt% sulfur, so a screen that sees only these two
/// numbers says the same of both. It is wrong about one of them wherever it draws its lines.
#[test]
fn a_screen_by_gravity_and_sulfur_is_wrong_about_one_of_two_look_alikes() {
    // A condensate of 48.0 API, a heavy oil of 17.78 and a medium one of 31.50: 141.5 / (API + 131.5), with water at 1,000,000.
    let cards = [
        card(1, 24, 0, 788_301),
        card(2, 62, 46, 947_883),
        card(3, 58, 28, 868_098),
    ];
    let sulfur_wt_pct = [0.05, 3.53, 1.95];
    let screen = WieheScreen::new(cards, 1000).unwrap();
    let truth = [&[(0, 50), (1, 50)][..], &[(2, 100)]].map(|volumes_ul| {
        let mass = |&(oil, ul): &(usize, u32)| cards[oil].density_fg_per_ul * u64::from(ul);
        let fill: Vec<_> = volumes_ul
            .iter()
            .map(|part| (cards[part.0].revision, i128::from(mass(part))))
            .collect();
        let total = volumes_ul.iter().map(mass).sum::<u64>() as f64;
        let api = 141.5 * 100e6 / total - 131.5;
        assert!((api - 31.50).abs() < 0.005, "{api}");
        let sulfur = volumes_ul
            .iter()
            .map(|part| mass(part) as f64 * sulfur_wt_pct[part.0])
            .sum::<f64>()
            / total;
        assert!((sulfur - 1.95).abs() < 0.005, "{sulfur}");
        let report = screen.assess_fill(&[], &fill).unwrap();
        (api, sulfur, report.worst(), report.closing().margin)
    });
    // (24 + 62) / 2 = 43 against 46, and 58 against 28.
    let margin = |numerator, denominator| {
        CompatMargin::Ratio(Fraction {
            numerator,
            denominator,
        })
    };
    assert_eq!(
        truth.map(|(_, _, verdict, ratio)| (verdict, ratio)),
        [
            (CompatVerdict::Incompatible, margin(43, 46)),
            (CompatVerdict::Compatible, margin(29, 14)),
        ]
    );
    // Lighter than the first number and sweeter than the second is let in.
    for (lightest, sourest) in [(30.0, 2.0), (30.0, 1.5), (35.0, 2.0)] {
        let wrong = truth.iter().filter(|(api, sulfur, verdict, _)| {
            let admits = *api > lightest && *sulfur < sourest;
            admits != (*verdict == CompatVerdict::Compatible)
        });
        assert_eq!(wrong.count(), 1, "{lightest} API, {sourest} wt%");
    }
}
