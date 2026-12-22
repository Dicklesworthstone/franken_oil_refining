//! Exact valuation from the physical quantities used for dispatch.
#[path = "../examples/crude_slate/assays.rs"]
mod assays;

use forl_flowsheet::hydroprocessing::{OilQuality, ProductLimits};
use forl_flowsheet::network::{AtomicWeights, Digest32, SimDurationNs};
use forl_flowsheet::slate::valuation::{PriceDeck, TreatingPoint};
use forl_flowsheet::slate::{Loads, PlanError, Resource};
use forl_unitops::coker::{DelayedCokerL1Card, parcel::CokerOperation};
use forl_unitops::slate::CrudeParcel;

const KG: i128 = 1_000_000_000_000_000_000;
const MOL: i128 = 1_000_000_000;

fn point(parcel: &CrudeParcel) -> TreatingPoint {
    TreatingPoint {
        name: "moderate".into(),
        parcel: parcel.digest(),
        physical: Digest32::of("forl.slate.test", b"train"),
        oil: OilQuality {
            oil_fg: KG,
            sulfur_fg: 10_000 * (KG / 1_000_000_000),
            nitrogen_fg: 5_000 * (KG / 1_000_000_000),
        },
        limits: ProductLimits {
            sulfur_ppbw: 10_000,
            nitrogen_ppbw: 5_000,
        },
        hydrogen_nmol: 5 * MOL / 2,
        amine_nmol: MOL,
        sru_sulfur_nmol: MOL / 2,
        recovered_sulfur_fg: KG / 100,
    }
}

#[test]
fn one_fg_beyond_either_limit_downgrades_the_entire_oil() {
    let crude = assays::parcel(true);
    let p = point(&crude);
    let deck = PriceDeck {
        treated_oil: 800_000,
        downgraded_oil: 400_000,
        hydrogen: 20_000,
        amine: 5_000,
        recovered_sulfur: 100_000,
        ..PriceDeck::default()
    };
    let accepted = deck.treat(&crude, p.clone()).unwrap();
    assert_eq!(accepted.value_micro_usd, 800_000 + 1_000 - 50_000 - 5_000);
    assert_eq!(
        accepted.loads,
        Loads::from([
            (Resource::HydrogenNmol, 5 * MOL / 2),
            (Resource::AmineNmol, MOL),
            (Resource::SulfurNmol, MOL / 2),
        ])
    );
    for oil in [
        OilQuality {
            sulfur_fg: p.oil.sulfur_fg + 1,
            ..p.oil
        },
        OilQuality {
            nitrogen_fg: p.oil.nitrogen_fg + 1,
            ..p.oil
        },
    ] {
        let low = deck
            .treat(&crude, TreatingPoint { oil, ..p.clone() })
            .unwrap();
        assert_eq!(low.value_micro_usd, 346_000);
        assert_ne!(low.physical, accepted.physical);
    }
    let mut relaxed = p.clone();
    relaxed.limits.sulfur_ppbw += 1;
    let same_grade = deck.treat(&crude, relaxed).unwrap();
    assert_eq!(same_grade.value_micro_usd, accepted.value_micro_usd);
    assert_ne!(same_grade.physical, accepted.physical);
    let credit = PriceDeck {
        hydrogen: -20_000,
        ..deck
    };
    let repriced = credit.treat(&crude, p).unwrap();
    assert_ne!(credit.digest(), deck.digest());
    assert_eq!(repriced.value_micro_usd, 846_000);
    assert_eq!(repriced.physical, accepted.physical);
}

#[test]
fn coking_and_residue_sale_each_use_the_same_charge_once() {
    let crude = assays::parcel(true);
    let weights = AtomicWeights::new(
        Digest32::of("forl.slate.test", b"mass"),
        &[
            (1, 1_000_000),
            (6, 12_000_000),
            (7, 14_000_000),
            (16, 32_000_000),
        ],
    )
    .unwrap();
    let run = DelayedCokerL1Card::default()
        .process_bottoms(
            &crude,
            &weights,
            CokerOperation {
                duration: SimDurationNs(1_000_000_000),
                ccr_wt_pct: 20.0,
                fot_k: 769.15,
                drum_pressure_barg: 1.5,
                recycle_frac: 0.10,
                drum_pairs: 2,
                fill_hours: 16,
            },
        )
        .unwrap();
    let prices = PriceDeck {
        coke: -25_301,
        gas: 342_919,
        naphtha: 558_461,
        gas_oil: 781_758,
        untreated_residue: 314_159,
        ..PriceDeck::default()
    };
    let [coker, sale] = prices.quote_bottoms(&crude, &run).unwrap();
    assert_eq!(coker.route.physical, run.digest());
    assert_ne!(sale.route.physical, coker.route.physical);
    assert_eq!(
        coker.route.loads,
        Loads::from([(Resource::CokerFeedFg, run.feed_fg())])
    );
    assert_eq!(
        sale.route.loads,
        Loads::from([(Resource::FuelOilFg, run.feed_fg())])
    );
    assert_eq!(
        coker.route.value_micro_usd * KG + coker.residual,
        run.coke_fg() * prices.coke
            + run.gas_fg() * prices.gas
            + run.naphtha_fg() * prices.naphtha
            + run.gas_oil_fg() * prices.gas_oil
    );
    assert_eq!(
        sale.route.value_micro_usd * KG + sale.residual,
        run.feed_fg() * prices.untreated_residue
    );
    assert!(sale.residual.abs() <= KG / 2 && coker.residual.abs() <= KG / 2);
    assert_eq!(
        prices.bottoms(&crude, &run).unwrap(),
        vec![coker.route, sale.route]
    );
    let reissued = assays::parcel_at(true, 2);
    assert_eq!(prices.bottoms(&reissued, &run), Err(PlanError::StaleParcel));
    assert_eq!(
        prices.treat(&reissued, point(&crude)),
        Err(PlanError::StaleParcel)
    );
}

#[test]
fn signed_ties_round_to_even_after_combining_mass_and_molar_lines() {
    let crude = assays::parcel(false);
    let mut p = point(&crude);
    p.oil = OilQuality {
        oil_fg: KG / 2,
        sulfur_fg: 0,
        nitrogen_fg: 0,
    };
    p.hydrogen_nmol = MOL / 2;
    for (treated_oil, hydrogen, rounded, residual) in [
        (1, 0, 0, KG / 2),
        (-1, 0, 0, -KG / 2),
        (3, 0, 2, -KG / 2),
        (-3, 0, -2, KG / 2),
        (1, -1, 1, 0),
        (-1, 1, -1, 0),
        (2, 1, 0, KG / 2),
    ] {
        let deck = PriceDeck {
            treated_oil,
            hydrogen,
            ..PriceDeck::default()
        };
        let q = deck.quote_treating(&crude, p.clone()).unwrap();
        assert_eq!((q.route.value_micro_usd, q.residual), (rounded, residual));
    }
}

#[test]
fn wide_products_are_evaluated_before_refusing_unrepresentable_value() {
    let crude = assays::parcel(true);
    for treated_oil in [i128::MAX, i128::MIN] {
        let deck = PriceDeck {
            treated_oil,
            ..PriceDeck::default()
        };
        let mut p = point(&crude);
        assert_eq!(
            deck.treat(&crude, p.clone()).unwrap().value_micro_usd,
            treated_oil
        );
        p.oil.oil_fg = 2 * KG;
        assert_eq!(deck.treat(&crude, p), Err(PlanError::Overflow));
    }
    let mut huge = point(&crude);
    huge.oil.oil_fg = i128::MAX;
    let deck = PriceDeck {
        treated_oil: KG,
        ..PriceDeck::default()
    };
    assert_eq!(deck.treat(&crude, huge).unwrap().value_micro_usd, i128::MAX);
}

#[test]
fn malformed_measurements_do_not_become_low_grade_sales_or_spurious_credits() {
    let crude = assays::parcel(false);
    let deck = PriceDeck::default();
    let p = point(&crude);
    let mut invalid = p.clone();
    invalid.limits.nitrogen_ppbw = 1_000_000_001;
    assert_eq!(deck.treat(&crude, invalid), Err(PlanError::InvalidLimits));
    for invalid in [
        TreatingPoint {
            amine_nmol: -1,
            ..p.clone()
        },
        TreatingPoint {
            hydrogen_nmol: i128::MIN,
            ..p.clone()
        },
        TreatingPoint {
            recovered_sulfur_fg: -1,
            ..p.clone()
        },
        TreatingPoint {
            sru_sulfur_nmol: 0,
            ..p.clone()
        },
        TreatingPoint {
            oil: OilQuality { oil_fg: 0, ..p.oil },
            ..p.clone()
        },
        TreatingPoint {
            oil: OilQuality {
                sulfur_fg: i128::MAX,
                ..p.oil
            },
            ..p
        },
    ] {
        assert_eq!(deck.treat(&crude, invalid), Err(PlanError::InvalidRoutes));
    }
}
