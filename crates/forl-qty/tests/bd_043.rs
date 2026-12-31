//! BD-043.1, BD-043.2, BD-043.3, and BD-044 acceptance tests for `forl-qty`:
//! W-QTY-1 through W-QTY-5, FX-EDR-10, and planted defect / honest control pairs for INV-QTY-01..08.

use forl_qty::{
    Additivity, Amount, BasisVolumeAmount, BlendRuleCardId, CapacityBasis, CapacityDenominator,
    CapacityStatus, CurrencyId, ElementVec, ExtBy, FailureFrequency, FxRate, HeatingValueBasis,
    HeatingValueDim, Ideality, IntegratedHazard, MassDim, MassMedium, MeasureUnitId, MicroMol,
    Money, NoBasis, ObservedTemp, Probability, QtyError, QtyLaw, Quantity, Rational,
    ReportingConvention, RinGal, RoundingMode, RoundingPoint, RoundingRule, ShrinkageCard,
    ShrinkageCardId, StdTemp, StepDelta, UnitPrice, VcfCardGrade, VcfRuleCard, VolumeBasis,
    VolumeStage, WeightBasis, blend_api_by_ideal_volume, combine_by_additivity,
    mass_in_air_to_vacuum, round_money,
};
use forl_types::{AxisStamp, QuadTemporalStamp, SimTimeNs, TimeAxis, UtcInstant, WorldId};
use std::num::{NonZeroU64, NonZeroU128};

const TICKET: RoundingRule = RoundingRule {
    mode: RoundingMode::HalfEven,
    granularity_minor: 1,
    at: RoundingPoint::CustodyTicket,
};

fn utc_stamp(t: i64) -> AxisStamp {
    AxisStamp::Utc(
        QuadTemporalStamp::new(
            TimeAxis::Utc,
            (UtcInstant(0), UtcInstant(1)),
            None,
            UtcInstant(t),
            UtcInstant(t),
            None,
        )
        .unwrap(),
    )
}

fn sim_stamp(t: i64) -> AxisStamp {
    AxisStamp::Sim(
        QuadTemporalStamp::new(
            TimeAxis::Sim(WorldId::parse("world-test-1").unwrap()),
            (SimTimeNs(0), SimTimeNs(1)),
            None,
            SimTimeNs(t),
            SimTimeNs(t),
            None,
        )
        .unwrap(),
    )
}

#[test]
fn w_qty_1_api_gravity_non_additive_blends_via_sg() {
    // Planted linear blend of NonAdditive API gravity refuses INV-QTY-03.
    let err = combine_by_additivity(
        &Additivity::NonAdditive {
            rule: BlendRuleCardId::parse("blend:api-from-sg").unwrap(),
        },
        &[(20.0, 0.5), (40.0, 0.5)],
    )
    .unwrap_err();
    assert!(matches!(
        err,
        QtyError::AdditivityRefused {
            law: QtyLaw::InvQty03,
            ..
        }
    ));

    // Honest control: blend 20 °API and 40 °API 50/50 by ideal volume via SG.
    // Plan W-QTY-1: SG = 0.87953 -> 29.38 °API, NOT 30.0.
    let (sg, api) = blend_api_by_ideal_volume(&[(20.0, 50.0), (40.0, 50.0)]).unwrap();
    assert!(
        (sg - 0.87953).abs() < 1e-4,
        "expected SG ~0.87953, got {sg}"
    );
    assert!(
        (api - 29.38).abs() < 0.02,
        "expected ~29.38 API (not 30.0), got {api}"
    );
    assert!((api - 30.0).abs() > 0.5);
}

#[test]
fn w_qty_2_and_bd_044_volume_stages_vcf_and_custody_gate() {
    let t90 = ObservedTemp::from_fahrenheit(90.0).unwrap();
    let tov_basis = VolumeBasis::new(VolumeStage::Tov { t_obs: t90 }, Ideality::Measured);

    // W-QTY-2: TOV 100,000.00 bbl @ 90°F - 200.00 FW -> GOV 99,800.00
    let (gov, gov_basis) = VcfRuleCard::tov_to_gov(100_000.0, &tov_basis, 200.0).unwrap();
    assert!((gov - 99_800.0).abs() < 1e-9);
    assert_eq!(gov_basis.stage.name(), "GOV");

    // Open equation card MUST refuse CustodyTicket settlement (INV-QTY-04 / BD-044).
    let open_card = VcfRuleCard::new(
        "vcf:open:crude",
        VcfCardGrade::OpenEquation,
        StdTemp::Std60F,
        0.00048,
        0.0,
    )
    .unwrap();
    let custody = ReportingConvention::CustodyTicket { rounding: TICKET };
    let err = open_card
        .gov_to_gsv_with_factors(gov, &gov_basis, 0.9850, 1.0000, &custody)
        .unwrap_err();
    assert!(matches!(err, QtyError::CustodyCardRequired { .. }));

    // Honest control: licensed custody table succeeds on CustodyTicket:
    // GOV 99,800.00 * CTL 0.9850 * CPL 1.0000 -> GSV 98,303.00; S&W 0.30% -> NSV 98,008.09.
    let custody_card = VcfRuleCard::new(
        "vcf:site-licensed:mpms-11-1",
        VcfCardGrade::LicensedCustodyTable,
        StdTemp::Std60F,
        0.00048,
        0.0,
    )
    .unwrap();
    let (gsv, gsv_basis) = custody_card
        .gov_to_gsv_with_factors(gov, &gov_basis, 0.9850, 1.0000, &custody)
        .unwrap();
    assert!(
        (gsv - 98_303.0).abs() < 1e-6,
        "expected GSV 98303.0, got {gsv}"
    );

    // Planted defect: double VCF (GSV -> GSV) refuses StageTransitionIllegal.
    let dup_err = custody_card
        .gov_to_gsv_with_factors(
            gsv,
            &gsv_basis,
            0.9850,
            1.0000,
            &ReportingConvention::Internal,
        )
        .unwrap_err();
    assert!(matches!(
        dup_err,
        QtyError::StageTransitionIllegal {
            from: "GSV",
            to: "GSV"
        }
    ));

    let (nsv, nsv_basis) = VcfRuleCard::gsv_to_nsv(gsv, &gsv_basis, 0.0030).unwrap();
    assert!(
        (nsv - 98_008.091).abs() < 1e-3,
        "expected NSV ~98008.09, got {nsv}"
    );
    assert_eq!(nsv_basis.stage.name(), "NSV");

    // Planted defect: IdealVol60 refuses admission to a conserved volume account (INV-QTY-02).
    let ideal_basis = VolumeBasis::new(
        VolumeStage::Gsv {
            std: StdTemp::Std60F,
        },
        Ideality::IdealVol60,
    );
    assert_eq!(
        ideal_basis.require_conserved_account().unwrap_err(),
        QtyError::IdealVolumeNotConserved
    );

    // ShrinkageCard blends light/heavy streams and produces positive shrinkage loss.
    let shrink = ShrinkageCard::open_default(ShrinkageCardId::parse("shrink:mpms-12-3").unwrap());
    let (actual, loss, shrink_basis) = shrink
        .blend(StdTemp::Std60F, 20_000.0, 70.0, 80_000.0, 22.0)
        .unwrap();
    assert!(loss > 0.0 && actual < 100_000.0);
    assert!(matches!(
        shrink_basis.ideal,
        Ideality::ShrinkageCorrected { .. }
    ));
}

#[test]
fn w_qty_3_mass_in_air_to_vacuum_and_basis_isolation() {
    // W-QTY-3: rho_air = 1.2, rho_w = 8000, rho_liq = 850 kg/m^3 -> ratio 1.00126.
    let medium = MassMedium::InAir {
        rho_air_kg_m3: 1.2,
        rho_weights_kg_m3: 8000.0,
    };
    let m_vac = mass_in_air_to_vacuum(1_000_000.0, medium, 850.0).unwrap();
    let ratio = m_vac / 1_000_000.0;
    assert!(
        (ratio - 1.001263).abs() < 1e-5,
        "expected ratio ~1.00126, got {ratio}"
    );

    // Planted defect: converting Vacuum again refuses INV-QTY-08.
    let err = mass_in_air_to_vacuum(m_vac, MassMedium::Vacuum, 850.0).unwrap_err();
    assert!(matches!(
        err,
        QtyError::BasisMismatch {
            law: QtyLaw::InvQty08,
            ..
        }
    ));

    // Planted defect: mixing HHV and LHV refuses INV-QTY-01.
    let unit = MeasureUnitId::parse("MJ/kg").unwrap();
    let hhv = Quantity::<HeatingValueDim, HeatingValueBasis>::new(
        45.5,
        unit.clone(),
        HeatingValueBasis::Hhv,
    )
    .unwrap();
    let lhv =
        Quantity::<HeatingValueDim, HeatingValueBasis>::new(42.8, unit, HeatingValueBasis::Lhv)
            .unwrap();
    assert!(matches!(
        hhv.checked_add(&lhv).unwrap_err(),
        QtyError::BasisMismatch { .. }
    ));

    // Planted defect: mixing differing VolumeBasis in BasisVolumeAmount refuses INV-QTY-01.
    let b60 = VolumeBasis::new(
        VolumeStage::Nsv {
            std: StdTemp::Std60F,
        },
        Ideality::Measured,
    );
    let b15 = VolumeBasis::new(
        VolumeStage::Nsv {
            std: StdTemp::Std15C,
        },
        Ideality::Measured,
    );
    let v1 = BasisVolumeAmount::new(1000, b60);
    let v2 = BasisVolumeAmount::new(1000, b15);
    assert!(matches!(
        v1.checked_add(&v2).unwrap_err(),
        QtyError::BasisMismatch {
            law: QtyLaw::InvQty01,
            ..
        }
    ));
}

#[test]
fn w_qty_4_element_vec_i128_never_overflows_on_multi_decade_crude_slate() {
    // W-QTY-4: 200,000 bbl/d crude H column = 3.513e15 umol H/day.
    // In i64, 2,626 days overflows i64::MAX (~9.223e18); in i128 ElementVec, 36,500 days (100 years)
    // accumulates cleanly without overflow.
    let daily_h: i64 = 3_513_000_000_000_000;
    assert!(daily_h.checked_mul(2_626).is_none());

    let delta = StepDelta([0, daily_h, 0, 0, 0, 0, 0, 0]);
    let mut cum = ElementVec::ZERO;
    for _ in 0..3_000 {
        cum = cum.checked_apply_delta(delta).unwrap();
    }
    assert_eq!(cum.0[1], i128::from(daily_h) * 3_000);

    // Planted overflow at i128::MAX refuses INV-QTY-06 instead of wrapping.
    let max_vec = ElementVec([i128::MAX, 0, 0, 0, 0, 0, 0, 0]);
    let err = max_vec
        .checked_apply_delta(StepDelta([1, 0, 0, 0, 0, 0, 0, 0]))
        .unwrap_err();
    assert!(matches!(
        err,
        QtyError::Overflow {
            law: QtyLaw::InvQty06,
            ..
        }
    ));

    // RinGal and MicroMol exact amounts work and refuse overflow.
    let r1 = Amount::<RinGal>::new(50_000);
    let r2 = Amount::<RinGal>::new(25_000);
    assert_eq!(r1.checked_add(r2).unwrap().value(), 75_000);
    assert!(
        Amount::<MicroMol>::new(i128::MAX)
            .checked_add(Amount::new(1))
            .is_err()
    );
}

#[test]
fn w_qty_5_exact_money_rounding_residuals_and_fx_axis_guard() {
    let usd = CurrencyId::parse("USD").unwrap();
    let cad = CurrencyId::parse("CAD").unwrap();
    let half_cent = Rational::new(1, NonZeroU128::new(2).unwrap());
    let rule = RoundingRule {
        mode: RoundingMode::HalfEven,
        granularity_minor: 1,
        at: RoundingPoint::FaSlot,
    };

    // W-QTY-5: two 0.5-cent effects rounded separately half-even give 0 cents each (0 total),
    // with each preserving its exact +1/2 cent residual; summed first gives 1 cent with 0 residual!
    let (m1, ev1) = round_money(rule, usd.clone(), half_cent).unwrap();
    let (m2, ev2) = round_money(rule, usd.clone(), half_cent).unwrap();
    assert_eq!(m1.minor, 0);
    assert_eq!(m2.minor, 0);
    assert_eq!(ev1.residual, half_cent);
    assert_eq!(ev2.residual, half_cent);
    let residual_sum = ev1.residual.checked_add(ev2.residual).unwrap();
    assert_eq!(residual_sum, Rational::from_int(1));

    let summed = half_cent.checked_add(half_cent).unwrap();
    let (m_sum, ev_sum) = round_money(rule, usd.clone(), summed).unwrap();
    assert_eq!(m_sum.minor, 1);
    assert_eq!(ev_sum.residual, Rational::from_int(0));

    // Currency mismatch refuses cleanly.
    let m_cad = Money::new(100, cad.clone());
    assert!(matches!(
        m_sum.checked_add(&m_cad).unwrap_err(),
        QtyError::CurrencyMismatch { .. }
    ));

    // UnitPrice exact multiplication.
    let price = UnitPrice {
        num: 7525, // $75.25 / bbl in cents
        den: NonZeroU64::new(1).unwrap(),
        ccy: usd.clone(),
        per: MeasureUnitId::parse("bbl").unwrap(),
        basis: None,
    };
    assert_eq!(
        price.exact_total_minor(100).unwrap(),
        Rational::from_int(752_500)
    );

    // FX rate refuses mixing Utc rate with Sim amount (BD-030 axis separation).
    let fx = FxRate {
        num: 135,
        den: NonZeroU64::new(100).unwrap(),
        from: usd.clone(),
        to: cad,
        stamp: utc_stamp(1_000),
    };
    assert!(matches!(
        fx.convert_exact(&usd, Rational::from_int(100), &sim_stamp(1_000))
            .unwrap_err(),
        QtyError::AxisMismatch { .. }
    ));
    let converted = fx
        .convert_exact(&usd, Rational::from_int(100), &utc_stamp(1_000))
        .unwrap();
    assert_eq!(converted, Rational::from_int(135));
}

#[test]
fn fx_edr_10_hazard_frequency_distinct_from_probability_and_capacity_window() {
    let rate = FailureFrequency::per_year(2.0).unwrap();
    assert_eq!(rate.value_per_year(), 2.0);

    // FX-EDR-10: H = 2 -> 0.8646647, H = 4 -> 0.9816844.
    let h2 = IntegratedHazard::new(2.0, (SimTimeNs(0), SimTimeNs(1_000)), "pump_running").unwrap();
    let p2 = Probability::from_integrated_hazard(&h2).unwrap();
    assert!((p2.value() - 0.8646647167633873).abs() < 1e-12);

    let h4 = IntegratedHazard::new(4.0, (SimTimeNs(0), SimTimeNs(2_000)), "pump_running").unwrap();
    let p4 = Probability::from_integrated_hazard(&h4).unwrap();
    assert!((p4.value() - 0.9816843611112658).abs() < 1e-12);

    // Demonstrated capacity requires an explicit window; Operable does not.
    assert!(
        CapacityBasis::new(
            CapacityDenominator::CalendarDay,
            CapacityStatus::Demonstrated,
            None
        )
        .is_err()
    );
    assert!(
        CapacityBasis::new(
            CapacityDenominator::CalendarDay,
            CapacityStatus::Demonstrated,
            Some((SimTimeNs(0), SimTimeNs(86_400_000_000_000)))
        )
        .is_ok()
    );

    // Canonical C1 encoding round-trips Quantity and canonicalizes -0.0 -> +0.0.
    let kg = MeasureUnitId::parse("kg").unwrap();
    let q_neg_zero = Quantity::<MassDim, NoBasis>::new(-0.0, kg.clone(), NoBasis).unwrap();
    let q_pos_zero = Quantity::<MassDim, NoBasis>::new(0.0, kg, NoBasis).unwrap();
    assert_eq!(q_neg_zero, q_pos_zero);
    assert_eq!(q_neg_zero.encode(), q_pos_zero.encode());
    let decoded = Quantity::<MassDim, NoBasis>::decode(&q_neg_zero.encode()).unwrap();
    assert_eq!(decoded, q_pos_zero);

    // Extensive & intensive weighted additivity smoke check.
    let ext = combine_by_additivity(
        &Additivity::Extensive { by: ExtBy::Mass },
        &[(10.0, 1.0), (20.0, 1.0)],
    )
    .unwrap();
    assert_eq!(ext, 30.0);
    let intw = combine_by_additivity(
        &Additivity::IntensiveWeighted {
            basis: WeightBasis::MassFraction,
        },
        &[(100.0, 1.0), (200.0, 3.0)],
    )
    .unwrap();
    assert_eq!(intw, 175.0);
}

#[test]
fn audit_regressions_rational_i128_min_rounding_fx_and_temp_bounds() {
    // Regression 1: Rational::new(i128::MIN, 1 << 127) must reduce to -1 / 1, NEVER +1 / 1.
    let min_half = Rational::new(i128::MIN, NonZeroU128::new(1u128 << 127).unwrap());
    assert_eq!(min_half.num(), -1);
    assert_eq!(min_half.den().get(), 1);

    // Regression 2: Rational::checked_add with large equal denominators uses GCD without overflowing.
    let big_den = NonZeroU128::new(10u128.pow(24)).unwrap();
    let r = Rational::new(1, big_den);
    let sum = r.checked_add(r).unwrap();
    assert_eq!(sum, Rational::new(2, big_den));

    // Regression 3: RoundingMode::HalfUp rounds ties away from zero symmetrically (+0.5 -> +1, -0.5 -> -1).
    let usd = CurrencyId::parse("USD").unwrap();
    let half_up = RoundingRule {
        mode: RoundingMode::HalfUp,
        granularity_minor: 1,
        at: RoundingPoint::Invoice,
    };
    let (pos_m, pos_ev) = round_money(
        half_up,
        usd.clone(),
        Rational::new(1, NonZeroU128::new(2).unwrap()),
    )
    .unwrap();
    let (neg_m, neg_ev) = round_money(
        half_up,
        usd.clone(),
        Rational::new(-1, NonZeroU128::new(2).unwrap()),
    )
    .unwrap();
    assert_eq!(pos_m.minor, 1);
    assert_eq!(neg_m.minor, -1);
    assert_eq!(
        pos_ev.residual,
        Rational::new(-1, NonZeroU128::new(2).unwrap())
    );
    assert_eq!(
        neg_ev.residual,
        Rational::new(1, NonZeroU128::new(2).unwrap())
    );

    // Regression 4: Non-positive FxRate refuses.
    let bad_fx = FxRate {
        num: 0,
        den: NonZeroU64::new(1).unwrap(),
        from: usd.clone(),
        to: CurrencyId::parse("CAD").unwrap(),
        stamp: utc_stamp(1_000),
    };
    assert!(matches!(
        bad_fx.convert_exact(&usd, Rational::from_int(100), &utc_stamp(1_000)),
        Err(QtyError::InvalidDomain {
            field: "FxRate.num",
            ..
        })
    ));

    // Regression 5: Huge finite Fahrenheit refuses instead of saturating to i64::MAX.
    assert!(ObservedTemp::from_fahrenheit(1e30).is_err());

    // Regression 6: VcfRuleCard::gov_to_gsv computes CTL/CPL directly and refuses empty card_id.
    assert!(
        VcfRuleCard::new(
            "   ",
            VcfCardGrade::OpenEquation,
            StdTemp::Std60F,
            0.0005,
            0.0
        )
        .is_err()
    );
    let card = VcfRuleCard::new(
        "vcf:open:direct",
        VcfCardGrade::OpenEquation,
        StdTemp::Std60F,
        0.00048,
        5e-6,
    )
    .unwrap();
    let gov_basis = VolumeBasis::new(
        VolumeStage::Gov {
            t_obs: ObservedTemp::from_fahrenheit(90.0).unwrap(),
        },
        Ideality::Measured,
    );
    let (gsv, gsv_basis) = card
        .gov_to_gsv(100_000.0, &gov_basis, 100.0, &ReportingConvention::Internal)
        .unwrap();
    assert!(gsv < 100_000.0 && gsv > 97_000.0);
    assert_eq!(gsv_basis.stage.name(), "GSV");

    // Regression 7: ShrinkageCard refuses negative coeff or unphysical shrinkage >= 1.0.
    let absurd = ShrinkageCard {
        card_id: ShrinkageCardId::parse("bad").unwrap(),
        coeff: 1.0,
    };
    assert!(absurd.shrinkage_fraction(50.0, 70.0, 50.0, 20.0).is_err());
}

/// 200,000 bbl/d bring 3.513e15 umol of hydrogen a day. 2^63 / 3.513e15 = 2,625.5, so a 64-bit column is full on day 2,626, in its eighth year.
#[test]
fn the_hydrogen_ledger_runs_thirty_years_and_a_64_bit_one_does_not() {
    const DAILY_UMOL: i64 = 3_513_000_000_000_000;
    let day = StepDelta([0, DAILY_UMOL, 0, 0, 0, 0, 0, 0]);
    let mut ledger = ElementVec::ZERO;
    let mut narrow = Some(0_i64);
    let mut full_on = None;
    // 30 x 365.25 days, rounded up.
    for today in 1..=10_958 {
        ledger = ledger.checked_apply_delta(day).unwrap();
        narrow = narrow.and_then(|sum| sum.checked_add(DAILY_UMOL));
        if narrow.is_none() && full_on.is_none() {
            full_on = Some(today);
        }
    }
    assert_eq!(full_on, Some(2_626));
    // 10,958 x 3.513e15.
    let hydrogen = 38_495_454_000_000_000_000;
    assert_eq!(ledger.0, [0, hydrogen, 0, 0, 0, 0, 0, 0]);
}
