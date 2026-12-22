//! RC-33.1: each model that carries an author's or an agency's name, against a value that a publication prints.
//!
//! CONTRACT.md, "Where the named models come from", lists the publications, the pages and what could not be confirmed.
use forl_assay::Digest32;
use forl_assay::compat::{CompatVerdict, WieheCard, WieheMethod, WieheScreen};
use forl_assay::d86::{D86Error, D86VolumeTemperaturesF};
use forl_assay::simdist::D2887WeightTemperaturesF;
use forl_assay::vacuum::{AbsoluteMmHg, ObservedTemp, VacuumObservation, WatsonFactor};
use forl_stream::ComponentIx;
use forl_thermo_bridge::vapor_pressure::LeeKeslerCard;
use forl_unitops::coker::decoking::{DrumOpening, METHANE_KG_PER_T_STEAM, OpeningReading};
use forl_unitops::coker::{gary_handwerk_yields, rcr_from_ccr};
use forl_unitops::fcc::delta_base_yield;
use forl_unitops::fouling::{FoulingCard, FoulingConditions, FoulingError, FoulingForm};
use forl_unitops::fug::{
    FugFeed, KeyRecoverySpec, UnderwoodOptions, design_column_at_reflux_multiple,
};
use forl_unitops::kremser::{absorbed_fraction, stripped_fraction};

#[track_caller]
fn near(name: &str, got: f64, printed: f64, tolerance: f64) {
    println!("{name}: {got:.6} against {printed}");
    assert!(
        (got - printed).abs() <= tolerance,
        "{name}: {got} against {printed}"
    );
}

/// API Technical Data Book, public ballot draft of chapter 3: the worked example of procedure 3A1.1 (PDF page 14), with the
/// temperatures measured on the same fraction. The first and last points are ours; the example starts at 10% and ends at 90%.
#[test]
fn d86_conversion_reproduces_the_api_example() {
    let curve = D86VolumeTemperaturesF::new([330., 350., 380., 404., 433., 469., 500.]).unwrap();
    let conversion = curve.to_tbp().unwrap();
    let calculated = &conversion.tbp_fahrenheit()[1..6];
    let printed = [316.5, 372.6, 411.2, 451.2, 496.7];
    let measured = [321.0, 371.0, 409.0, 447.0, 491.0];
    for i in 0..5 {
        // The example adds rounded gaps.
        near("API 3A1.1, F", calculated[i], printed[i], 0.11);
        println!("  measured {}", measured[i]);
        assert!((calculated[i] - measured[i]).abs() < 6.0);
    }
}

/// The limits of procedure 3A1.1 (PDF pages 11 and 13): the widest gap in each interval, and a median of 600 °F.
#[test]
fn d86_conversion_refuses_outside_the_api_limits() {
    let convert = |f: [f64; 7]| D86VolumeTemperaturesF::new(f).unwrap().to_tbp();
    let base = [200.0, 300.0, 550.0, 600.0, 740.0, 840.0, 1000.0];
    assert!(convert(base).is_ok());
    let mut too_heavy = base;
    too_heavy[3] = 600.5;
    assert_eq!(convert(too_heavy), Err(D86Error::MedianOutsideCalibration));
    for (lower_point, widest) in [100.0, 250.0, 250.0, 150.0, 100.0].into_iter().enumerate() {
        let gaps = |wide: f64| {
            let mut gaps = [40.0; 6];
            gaps[lower_point] = wide;
            let mut f = [0.0; 7];
            f[0] = 100.0;
            for i in 0..6 {
                f[i + 1] = f[i] + gaps[i];
            }
            f
        };
        assert!(convert(gaps(widest)).is_ok(), "gap {lower_point}");
        let refused = convert(gaps(widest + 0.5));
        assert_eq!(
            refused,
            Err(D86Error::GapOutsideCalibration { lower_point })
        );
    }
}

/// The same draft's worked example of procedure 3A3.1 (PDF pages 21 and 22), which the API keeps for reference only.
#[test]
fn simulated_distillation_reproduces_the_api_example() {
    let run = [293., 305., 324., 336., 344., 359., 369.];
    let conversion = D2887WeightTemperaturesF::through_95(run)
        .unwrap()
        .to_tbp()
        .unwrap();
    let printed = [322.2, 327.7, 332.4, 336.0, 339.6, 350.1, 357.4];
    let measured = [321.0, 322.0, 326.0, 332.0, 337.0, 345.0, 348.0];
    for (i, got) in conversion.tbp_fahrenheit().iter().enumerate() {
        near("API 3A3.1, F", *got, printed[i], 0.11);
        println!("  measured {}", measured[i]);
        assert!((got - measured[i]).abs() < 10.0);
    }
}

/// US patent 5,871,634, example 1: a refinery added Souedie crude to a tank that held Forties, 60 parts to 40, and got sludge,
/// fouled exchangers and a coked furnace. The same blend loaded the other way round ran clean. The patent's onset, 69%
/// Forties, comes from putting 64 for a blending number that it gives as 62; its own numbers make 67%.
#[test]
fn loading_order_decides_as_it_did_in_the_refinery() {
    let id = |tag: u8| Digest32::from_bytes([tag; 32]);
    let oil = |tag, density_fg_per_ul, sbn_milli, in_milli| WieheCard {
        revision: id(tag),
        evidence: id(tag + 10),
        method: WieheMethod::HeptaneDilution,
        density_fg_per_ul,
        sbn_milli,
        in_milli,
    };
    // 0.791 and 0.874 g/ml, in fg per µL.
    let (forties, souedie) = (791_000_000_000, 874_000_000_000);
    let screen = WieheScreen::new(
        [
            oil(1, forties, 27_000, 11_500),
            oil(2, souedie, 62_000, 38_500),
        ],
        1000,
    )
    .unwrap();
    let forties = |ul: i128| [(id(1), ul * i128::from(forties))];
    let souedie = |ul: i128| [(id(2), ul * i128::from(souedie))];

    let sludge = screen.assess_fill(&forties(40), &souedie(60)).unwrap();
    assert_eq!(sludge.worst(), CompatVerdict::Incompatible);
    assert_eq!(sludge.closing().verdict, CompatVerdict::Compatible);
    let end = sludge.incompatible_span().unwrap().end;
    let share_added = end.numerator as f64 / end.denominator as f64;
    let onset = 40.0 / (40.0 + 60.0 * share_added);
    near("Forties at the onset", onset, 23.5 / 35.0, 1e-9);

    let clean = screen.assess_fill(&souedie(60), &forties(40)).unwrap();
    assert_eq!(clean.worst(), CompatVerdict::Compatible);
    assert!(clean.incompatible_span().is_none());
}

/// J. Jechura, Colorado School of Mines, CBEN 409 "Product Blending & Optimization", 2019, p. 16: a base yield of 8.1, one
/// step in the Watson factor at 1.0 and half a step in gravity at 3.6.
#[test]
fn delta_base_yield_reproduces_the_printed_example() {
    let y = delta_base_yield(8.1, &[(1.0, 1.0), (3.6, 0.5)]);
    near("C5-180 yield", y, 10.9, 1e-12);
}

/// API procedure 3A1.1 again, in two teaching texts. J. Jechura, Colorado School of Mines, CBEN 409 "Feedstocks &
/// Products", 2019, p. 101, a whole curve; Fahim, Alsahhaf and Elkilani, "Fundamentals of Petroleum Refining", 2010, Table
/// E3.12.2, p. 61, temperature gaps. The book's Table 3.3 prints the exponent 0.7750 for 70 to 90%; its own example uses 0.755.
#[test]
fn d86_conversion_reproduces_two_printed_examples() {
    let tbp = |f: [f64; 7]| {
        *D86VolumeTemperaturesF::new(f)
            .unwrap()
            .to_tbp()
            .unwrap()
            .tbp_fahrenheit()
    };
    let whole = tbp([91.0, 128.0, 174.0, 218.0, 267.0, 330.0, 415.0]);
    for (got, printed) in whole
        .into_iter()
        .zip([14.3, 79.5, 155.6, 218.4, 279.9, 349.3, 538.0])
    {
        near("API 3A1.1, Mines p. 101, F", got, printed, 0.051);
    }
    let gaps = [31.5, 41.4, 44.1, 53.1, 72.0];
    let mut f = [0.0; 7];
    f[3] = 200.0;
    f[2] = f[3] - gaps[2];
    f[1] = f[2] - gaps[1];
    f[0] = f[1] - gaps[0];
    f[4] = f[3] + gaps[3];
    f[5] = f[4] + gaps[4];
    f[6] = f[5] + 40.0;
    let t = tbp(f);
    // The book rounds its exponents, hence a tenth of a degree.
    for (i, printed) in [59.14, 70.57, 62.86, 65.67, 76.81].into_iter().enumerate() {
        near(
            "API 3A1.1, Fahim p. 61, gap in F",
            t[i + 1] - t[i],
            printed,
            0.1,
        );
    }
}

/// Maxwell and Bonnell's 1955 charts as equations. Mines p. 94: 437 F at 40 mmHg is 1094.98 R at one atmosphere (K = 12).
#[test]
fn vacuum_boiling_point_reproduces_the_printed_example() {
    let kelvin = VacuumObservation {
        temperature: ObservedTemp::from_fahrenheit(437.0).unwrap(),
        pressure: AbsoluteMmHg::new(40.0).unwrap(),
        watson: WatsonFactor::new(12.0).unwrap(),
    }
    .atmospheric_tbp()
    .unwrap()
    .kelvin();
    near("Maxwell-Bonnell, R", kelvin * 1.8, 1094.98, 0.05);
    // The equation used covers 1.7 to 1817 mmHg; the card stays inside.
    assert!(AbsoluteMmHg::new(1.7).is_err());
    assert!(AbsoluteMmHg::new(2.0).is_ok());
}

/// Wikipedia, "Lee-Kesler method": benzene at 353.15 K from Tc 562.12 K, Pc 4898 kPa and 0.2120 gives 99.69 kPa. The 1975 paper
/// was not read, so its temperature range is not confirmed.
#[test]
fn lee_kesler_reproduces_the_printed_benzene_example() {
    let card = LeeKeslerCard::new(562.12, 4.898e6, 0.2120, 300.0, 500.0).unwrap();
    let kpa = card.saturation_pressure_pa(353.15).unwrap() / 1000.0;
    near("Lee-Kesler benzene, kPa", kpa, 99.69, 0.01);
}

/// NPTEL (IIT Guwahati), Mass Transfer Operation 1, module 5 lecture 8, example 5.4: 22.50 stages at total reflux, 2.47
/// minimum reflux and 48.89 stages at 1.2 times that, by Fenske, Underwood and Molokanov's fit (Eq. 5.92) to Gilliland's curve.
#[test]
fn the_shortcut_column_reproduces_a_printed_design() {
    let ix = ComponentIx;
    let feed = [(0, 10, 4.0), (1, 55, 1.0), (2, 35, 0.75)].map(|(i, mol, alpha)| FugFeed {
        component: ix(i),
        amount_nmol: mol * 1_000_000_000,
        relative_volatility: alpha,
    });
    let design = design_column_at_reflux_multiple(
        &feed,
        KeyRecoverySpec {
            light_key: ix(1),
            heavy_key: ix(2),
            light_to_distillate: 0.995,
            heavy_to_distillate: 8.242 / 35.0,
        },
        1.2,
        UnderwoodOptions {
            feed_liquid_fraction: 1.0,
            root_tolerance: 1e-9,
            iteration_budget: 60,
        },
    )
    .unwrap();
    near("Fenske stages", design.minimum_stages, 22.50, 0.02);
    // The lecture rounds the Underwood root to 0.83 before it divides by 0.75 - 0.83.
    near("Underwood reflux", design.minimum_reflux, 2.47, 0.10);
    near("Gilliland stages", design.required_stages, 48.89, 0.4);
}

/// Kremser's equation is an identity of equal stages, so the check is the stages themselves, solved one by one.
#[test]
fn kremser_agrees_with_a_column_solved_tray_by_tray() {
    for (stages, liquid, vapor, k) in [(1, 1.3, 1.0, 0.7), (6, 1.1, 1.0, 0.9), (12, 0.8, 1.0, 1.4)]
    {
        // Gas enters at the bottom with y = 1. From the top down, x of tray n follows from the balance over the trays above.
        let mut y_top = 1.0;
        let mut y = y_top;
        for _ in 0..stages {
            let x = y / k;
            y = (liquid * x + vapor * y_top) / vapor;
        }
        y_top /= y;
        let name = format!("Kremser, {stages} stages");
        let got = absorbed_fraction(stages, liquid, vapor, k).unwrap();
        near(&name, got, 1.0 - y_top, 1e-12);
        // Stripping is the same algebra with the roles of the phases exchanged.
        let stripped = stripped_fraction(stages, vapor, liquid, 1.0 / k).unwrap();
        near(&name, stripped, got, 1e-12);
    }
}

/// Fahim et al. 2010, example E6.3, p. 141: Conradson carbon 15 wt% gives gas 9.96, naphtha 16.44, coke 24.00, gas oil 49.61.
#[test]
fn gary_and_handwerk_reproduce_the_printed_example() {
    let y = gary_handwerk_yields(15.0).unwrap();
    near("G&H gas", y.gas, 9.96, 0.005_1);
    near("G&H naphtha", y.naphtha, 16.44, 0.005_1);
    near("G&H coke", y.coke, 24.00, 0.005_1);
    near("G&H gas oil", y.gas_oil, 49.61, 0.005_1);
}

/// Mines p. 142 prints the formula and no example: exp(-0.236 + 0.883 ln 20 + 0.0657 ln² 20), worked separately.
#[test]
fn ramsbottom_from_conradson_follows_the_printed_formula() {
    near(
        "RCR at CCR 20",
        rcr_from_ccr(20.0).unwrap(),
        20.062_461,
        1e-6,
    );
}

/// Table A1 of Wilson, Ishiyama and Polley (2017) gives Panchal's exponents. Polley's own form is printed in three ways; the
/// one here is that of two reviews (Processes 2023, 11, 1036, Table 2; Energies 2023, 16, 2812, Table 2).
#[test]
fn fouling_forms_follow_the_printed_equations() {
    let conditions = FoulingConditions {
        reynolds: 30_000.0,
        prandtl: 12.0,
        bulk_temperature_k: 450.0,
        wall_temperature_k: 550.0,
        wall_shear_pa: 5.0,
        compatibility_multiplier: 1.0,
    };
    let (alpha, energy, gamma) = (1.0e-3, 48_000.0, 1.0e-13);
    let rates = |form| {
        FoulingCard::new(form, alpha, energy, gamma, 0.0, 0.0)
            .unwrap()
            .rates(&conditions)
            .unwrap()
    };
    let arrhenius = |t: f64| (-energy / (8.314_462_618_153_24 * t)).exp();
    let (re, pr) = (conditions.reynolds, conditions.prandtl);
    let panchal = rates(FoulingForm::Panchal1999 {
        re_exp: -0.66,
        pr_exp: -0.33,
    });
    let made = alpha * re.powf(-0.66) * pr.powf(-0.33) * arrhenius(505.0);
    near(
        "Panchal",
        panchal.deposition_m2_k_per_w_s / made,
        1.0,
        1e-12,
    );
    near(
        "Panchal, removed",
        panchal.removal_m2_k_per_w_s / (gamma * 5.0),
        1.0,
        1e-12,
    );
    let polley = rates(FoulingForm::Polley2002 {
        re_exp: -0.8,
        pr_exp: -0.33,
        removal_re_exp: 0.8,
    });
    let made = alpha * re.powf(-0.8) * pr.powf(-0.33) * arrhenius(550.0);
    near("Polley", polley.deposition_m2_k_per_w_s / made, 1.0, 1e-12);
    let removed = gamma * re.powf(0.8);
    near(
        "Polley, removed",
        polley.removal_m2_k_per_w_s / removed,
        1.0,
        1e-12,
    );
}

/// Two published sets of constants, each checked against the other source that prints it, per kWh: 30.2e6 and 1.45e-4 for
/// Ebert and Panchal, 53,000 and 1.45e-4 for Panchal (Wilson, Ishiyama and Polley 2017, Fig. 2 and Table 1).
#[test]
fn published_fouling_constants_agree_between_two_sources_and_keep_to_their_range() {
    const J_PER_KWH: f64 = 3.6e6;
    let at = |film_k: f64, shear: f64| FoulingConditions {
        reynolds: 1.0,
        prandtl: 1.0,
        bulk_temperature_k: film_k,
        wall_temperature_k: film_k,
        wall_shear_pa: shear,
        compatibility_multiplier: 1.0,
    };
    for (name, card, film_k, energy, a_kwh) in [
        (
            "Ebert-Panchal",
            FoulingCard::ebert_panchal_1995(),
            660.0,
            68_000.0,
            30.2e6,
        ),
        (
            "Panchal",
            FoulingCard::panchal_1999(),
            503.0,
            48_000.0,
            53_000.0,
        ),
    ] {
        let card = card.unwrap();
        let rates = card.rates(&at(film_k, 1.0)).unwrap();
        let factor = (-energy / (8.314_462_618_153_24 * film_k)).exp();
        // Printed to two figures in one source and to two or three in the other.
        let a = rates.deposition_m2_k_per_w_s / factor * J_PER_KWH;
        near(&format!("{name}, a per kWh"), a / a_kwh, 1.0, 0.05);
        let c = rates.removal_m2_k_per_w_s * J_PER_KWH;
        near(&format!("{name}, c per kWh"), c / 1.45e-4, 1.0, 0.005);
        assert_eq!(
            FoulingCard::decode(&card.encode()).unwrap().digest(),
            card.digest()
        );
    }
    let refused = |card: &FoulingCard, film| card.rates(&at(film, 1.0)).unwrap_err();
    let furnace = FoulingCard::ebert_panchal_1995().unwrap();
    for film in [633.0, 694.0] {
        assert_eq!(refused(&furnace, film), FoulingError::OutsideRange);
        assert_eq!(refused(&furnace, film).refusal_code(), Some(106));
    }
    let rigs = FoulingCard::panchal_1999().unwrap();
    assert_eq!(refused(&rigs, 450.0), FoulingError::OutsideRange);
    assert!(rigs.clone().within([700.0, 600.0]).is_err());
    // The review's Fig. 4 reports a negative rate for this set at its benchmark condition.
    let benchmark = FoulingConditions {
        reynolds: 17_100.0,
        prandtl: 10.0,
        ..at(503.0, 7.2)
    };
    assert!(rigs.rates(&benchmark).unwrap().net_m2_k_per_w_s < 0.0);
}

fn drum(water_height_ft: f64, reading: OpeningReading) -> DrumOpening {
    DrumOpening {
        diameter_ft: 26.0,
        height_ft: 90.0,
        outage_ft: 20.0,
        water_height_ft,
        reading,
    }
}

/// 40 CFR 98.253(i), equations Y-18a to Y-18f, worked separately in 40-digit decimal arithmetic. The rule prints no example.
#[test]
fn decoking_methane_follows_the_rule_in_force() {
    let release = |water, reading| {
        drum(water, reading)
            .release(METHANE_KG_PER_T_STEAM)
            .unwrap()
    };
    let covered = release(75.0, OpeningReading::OverheadPsig(5.0));
    near("Y-18a coke, t", covered.coke_t, 709.852_284_856_574_6, 1e-9);
    near(
        "Y-18b water, t",
        covered.water_t,
        573.403_491_133_209_1,
        1e-9,
    );
    near("Y-18d opening, F", covered.opening_f, 234.675, 1e-9);
    near(
        "Y-18e steam, t",
        covered.steam_t,
        16.192_024_495_398_67,
        1e-10,
    );
    near(
        "Y-18f methane, t",
        covered.methane_t,
        0.127_916_993_513_649_5,
        1e-12,
    );
    // Water over half of the bed only (the amendment of 2024), and thermometers in place of the pressure.
    let half = release(
        35.0,
        OpeningReading::TemperaturesF {
            overhead: 240.0,
            bottom: 230.0,
        },
    );
    near(
        "Y-18b half covered, t",
        half.water_t,
        250.864_027_370_779,
        1e-9,
    );
    near(
        "Y-18f half covered, t",
        half.methane_t,
        0.074_787_069_386_734_99,
        1e-12,
    );
    // Readings below 216 and 212 F count as 216 and 212 F.
    let cold = release(
        75.0,
        OpeningReading::TemperaturesF {
            overhead: 150.0,
            bottom: 120.0,
        },
    );
    near("Y-18c floors, F", cold.opening_f, 214.0, 1e-12);
    near(
        "Y-18f floors, t",
        cold.methane_t,
        0.011_282_645_513_883_09,
        1e-13,
    );
}

#[test]
fn decoking_refuses_what_the_rule_cannot_describe() {
    let refused = |d: DrumOpening, factor| d.release(factor).unwrap_err().refusal_code();
    let vented = OpeningReading::OverheadPsig(5.0);
    let mut full = drum(75.0, vented);
    full.outage_ft = 90.0;
    let mut nan = drum(75.0, vented);
    nan.diameter_ft = f64::NAN;
    for bad in [full, nan, drum(91.0, vented), drum(-1.0, vented)] {
        assert_eq!(refused(bad, METHANE_KG_PER_T_STEAM), None);
    }
    assert_eq!(refused(drum(75.0, vented), f64::NAN), None);
    assert_eq!(
        refused(
            drum(
                75.0,
                OpeningReading::TemperaturesF {
                    overhead: f64::NAN,
                    bottom: 212.0
                }
            ),
            METHANE_KG_PER_T_STEAM
        ),
        None
    );
    // Y-18d turns over at 40.1 psig; a higher pressure would read as a cooler drum.
    for psig in [-0.1, 41.0, f64::NAN] {
        assert_eq!(
            refused(
                drum(75.0, OpeningReading::OverheadPsig(psig)),
                METHANE_KG_PER_T_STEAM
            ),
            Some(110)
        );
    }
}
