//! BD-043.1, BD-043.2, and BD-044 acceptance tests for `forl-qty`: W-QTY-1 through W-QTY-3, and planted defect / honest
//! control pairs for their laws. Money, ledgers and hazards are in `bd_043_3.rs`.

use forl_qty::{
    Additivity, BasisVolumeAmount, BlendRuleCardId, CapacityBasis, CapacityDenominator,
    CapacityStatus, ExtBy, HeatingValueBasis, HeatingValueDim, Ideality, MassDim, MassMedium,
    MeasureUnitId, NoBasis, ObservedTemp, QtyError, QtyLaw, Quantity, ReportingConvention,
    RoundingMode, RoundingPoint, RoundingRule, ShrinkageCard, ShrinkageCardId, StdTemp,
    VcfCardGrade, VcfRuleCard, VolumeBasis, VolumeStage, WeightBasis, blend_api_by_ideal_volume,
    combine_by_additivity, mass_in_air_to_vacuum,
};
use forl_types::SimTimeNs;

const TICKET: RoundingRule = RoundingRule {
    mode: RoundingMode::HalfEven,
    granularity_minor: 1,
    at: RoundingPoint::CustodyTicket,
};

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
fn a_demonstrated_capacity_needs_its_window() {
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
fn audit_regressions_of_temperatures_and_cards() {
    // Huge finite Fahrenheit refuses instead of saturating to i64::MAX.
    assert!(ObservedTemp::from_fahrenheit(1e30).is_err());

    // VcfRuleCard::gov_to_gsv computes CTL/CPL directly and refuses empty card_id.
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

    // ShrinkageCard refuses negative coeff or unphysical shrinkage >= 1.0.
    let absurd = ShrinkageCard {
        card_id: ShrinkageCardId::parse("bad").unwrap(),
        coeff: 1.0,
    };
    assert!(absurd.shrinkage_fraction(50.0, 70.0, 50.0, 20.0).is_err());
}
