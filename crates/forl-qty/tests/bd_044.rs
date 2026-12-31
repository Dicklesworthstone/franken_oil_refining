//! BD-044 acceptance tests: `IdealVol60` non-conserved accounting, `VcfRuleCard` + `ShrinkageCard`
//! (ORC-07 Jechura benchmark), `NonCustody` delivery without licensed API MPMS 11.1 tables,
//! registered `209 custody_grade_without_licensed_table` refusal, and rejection of bundled defaults.

use forl_qty::{
    CustodyStatus, IdealVol60Account, Ideality, LicensedTableHook, LicensedTableSource,
    ObservedTemp, QtyError, ReportingConvention, RoundingMode, RoundingPoint, RoundingRule,
    ShrinkageCard, ShrinkageCardId, StdTemp, VcfCardGrade, VcfRuleCard, VolumeBasis, VolumeStage,
};
use forl_types::Digest32;

const TICKET: RoundingRule = RoundingRule {
    mode: RoundingMode::HalfEven,
    granularity_minor: 1,
    at: RoundingPoint::CustodyTicket,
};

#[test]
fn ideal_vol_60_is_additive_under_mixing_but_refused_as_conserved_closure() {
    let light = IdealVol60Account::new(5_000.0).unwrap();
    let heavy = IdealVol60Account::new(95_000.0).unwrap();
    let mixed = light.mix(heavy).unwrap();
    assert!((mixed.bbl() - 100_000.0).abs() < 1e-12);

    // Planted: attempting to reconcile IdealVol60 as a conserved closure fails INV-QTY-02.
    assert_eq!(
        mixed.assert_conserved_closure(),
        Err(QtyError::IdealVolumeNotConserved)
    );
    assert_eq!(
        mixed.basis().require_conserved_account(),
        Err(QtyError::IdealVolumeNotConserved)
    );
}

#[test]
fn standard_volume_blend_reproduces_orc_07_shrinkage_loss() {
    // §14.9 / ORC-07 (Jechura [V]): 5,000 bbl of 86.5 °API into 95,000 bbl of 30.7 °API.
    // Expected: S ≈ 0.0972%, V_mix ≈ 99,903 bbl (ideal sum overstates by ~97 bbl).
    let id = ShrinkageCardId::parse("shrink:mpms-12-3:jechura").unwrap();
    let card = ShrinkageCard::open_default(id.clone());
    let frac = card
        .shrinkage_fraction(5_000.0, 86.5, 95_000.0, 30.7)
        .unwrap();
    let pct = frac * 100.0;
    assert!(
        (pct - 0.0972).abs() < 0.002,
        "ORC-07 shrinkage percent {pct:.5}% outside expected 0.0972%"
    );

    let (actual_bbl, loss_bbl, basis) = card
        .blend(StdTemp::Std60F, 5_000.0, 86.5, 95_000.0, 30.7)
        .unwrap();
    assert!(
        (actual_bbl - 99_903.0).abs() < 2.0,
        "expected ~99,903 bbl, got {actual_bbl:.3}"
    );
    assert!(
        (loss_bbl - 97.2).abs() < 2.0,
        "expected ~97.2 bbl shrinkage loss, got {loss_bbl:.3}"
    );
    assert_eq!(basis.ideal, Ideality::ShrinkageCorrected { card: id });
    assert!(basis.require_conserved_account().is_ok());
}

#[test]
fn missing_licensed_table_delivers_non_custody_and_custody_request_refuses_209() {
    let open = VcfRuleCard::new(
        "vcf:open:mpms-11-1-approx",
        VcfCardGrade::OpenEquation,
        StdTemp::Std60F,
        0.00048,
        4.5e-6,
    )
    .unwrap();
    let gov_basis = VolumeBasis::new(
        VolumeStage::Gov {
            t_obs: ObservedTemp::from_fahrenheit(85.0).unwrap(),
        },
        Ideality::Measured,
    );

    // 1. Internal request without licensed hook -> NonCustody result, no refusal.
    let internal = open
        .gov_to_gsv_with_hook(
            100_000.0,
            &gov_basis,
            50.0,
            &ReportingConvention::Internal,
            None,
        )
        .unwrap();
    assert!(matches!(internal.custody, CustodyStatus::NonCustody { .. }));
    assert!(internal.refusal.is_none());
    assert!(internal.gsv_bbl > 98_000.0 && internal.gsv_bbl < 99_500.0);

    // 2. Custody-grade request without licensed hook -> registered 209 refusal (exit 3),
    //    AND the result is STILL delivered labelled NonCustody (§60.9, BD-044).
    let custody_req = ReportingConvention::CustodyTicket { rounding: TICKET };
    let custody_missing = open
        .gov_to_gsv_with_hook(100_000.0, &gov_basis, 50.0, &custody_req, None)
        .unwrap();
    assert!(matches!(
        custody_missing.custody,
        CustodyStatus::NonCustody { .. }
    ));
    assert!((custody_missing.gsv_bbl - internal.gsv_bbl).abs() < 1e-12);
    let refusal = custody_missing
        .refusal
        .expect("custody-grade request without hook must carry registered 209 refusal");
    assert_eq!(refusal.code().value(), 209);
    assert_eq!(refusal.key(), "custody_grade_without_licensed_table");
    assert_eq!(refusal.exit().value(), 3);
    assert_eq!(refusal.raised_by(), "forl-qty");
}

#[test]
fn bundled_default_table_is_refused_and_user_supplied_hook_resolves_custody_grade() {
    let open = VcfRuleCard::new(
        "vcf:site-ca-15c",
        VcfCardGrade::OpenEquation,
        StdTemp::Std15C,
        0.00046,
        5.0e-6,
    )
    .unwrap();
    let gov_basis = VolumeBasis::new(
        VolumeStage::Gov {
            t_obs: ObservedTemp::from_fahrenheit(77.0).unwrap(),
        },
        Ideality::Measured,
    );
    let custody_req = ReportingConvention::CustodyTicket { rounding: TICKET };

    // Planted defect: a bundled default table offered as custody grade MUST be refused.
    let bundled = LicensedTableHook {
        hook_id: "bundled:default:mpms-11-1".into(),
        source: LicensedTableSource::BundledDefault,
        table_digest: Digest32::of("forl.test.bundled.v1", b"default-table"),
        ctl_factor: 0.9912,
        cpl_factor: 1.0003,
    };
    assert!(matches!(
        open.gov_to_gsv_with_hook(50_000.0, &gov_basis, 60.0, &custody_req, Some(&bundled)),
        Err(QtyError::CustodyCardRequired { .. })
    ));

    // Honest control: user-supplied licensed hook resolves to CustodyGrade with no refusal.
    let digest = Digest32::of("forl.test.user-mpms.v1", b"operator-licensed-mpms-11-1");
    let user_hook =
        LicensedTableHook::user_supplied("site:licensed:mpms-11-1-2004", digest, 0.9912, 1.0003)
            .unwrap();
    let delivered = open
        .gov_to_gsv_with_hook(50_000.0, &gov_basis, 60.0, &custody_req, Some(&user_hook))
        .unwrap();
    assert_eq!(
        delivered.custody,
        CustodyStatus::CustodyGrade {
            hook_id: "site:licensed:mpms-11-1-2004".into(),
            table_digest: digest,
        }
    );
    assert!(delivered.refusal.is_none());
    assert!((delivered.gsv_bbl - 50_000.0 * 0.9912 * 1.0003).abs() < 1e-9);
    assert_eq!(
        delivered.basis.stage,
        VolumeStage::Gsv {
            std: StdTemp::Std15C
        }
    );

    // Duplicate VCF (GSV -> GSV) still refused even with a valid hook.
    assert!(matches!(
        open.gov_to_gsv_with_hook(
            delivered.gsv_bbl,
            &delivered.basis,
            60.0,
            &custody_req,
            Some(&user_hook),
        ),
        Err(QtyError::StageTransitionIllegal {
            from: "GSV",
            to: "GSV"
        })
    ));
}

#[test]
fn vcf_hook_and_shrinkage_edge_cases_refuse_invalid_domain_and_ideal_custody() {
    // 1. All-zero placeholder digest is refused on LicensedTableHook.
    assert!(matches!(
        LicensedTableHook::user_supplied(
            "site:zero-digest",
            Digest32::from_bytes([0u8; 32]),
            0.99,
            1.00,
        ),
        Err(QtyError::InvalidDomain {
            field: "LicensedTableHook.table_digest",
            ..
        })
    ));

    let open = VcfRuleCard::new(
        "vcf:edge-check",
        VcfCardGrade::OpenEquation,
        StdTemp::Std60F,
        0.00048,
        4.5e-6,
    )
    .unwrap();
    let digest = Digest32::of("forl.test.user-mpms.v1", b"valid-table");
    let hook = LicensedTableHook::user_supplied("site:licensed", digest, 0.99, 1.00).unwrap();
    let measured_gov = VolumeBasis::new(
        VolumeStage::Gov {
            t_obs: ObservedTemp::from_fahrenheit(80.0).unwrap(),
        },
        Ideality::Measured,
    );
    let ideal_gov = VolumeBasis::new(
        VolumeStage::Gov {
            t_obs: ObservedTemp::from_fahrenheit(80.0).unwrap(),
        },
        Ideality::IdealVol60,
    );
    let custody = ReportingConvention::CustodyTicket { rounding: TICKET };

    // 2. Negative / NaN gauge pressure is rejected even when a licensed hook is supplied.
    assert!(matches!(
        open.gov_to_gsv_with_hook(10_000.0, &measured_gov, -5.0, &custody, Some(&hook)),
        Err(QtyError::InvalidDomain {
            field: "gauge_pressure_psi",
            ..
        })
    ));
    assert!(matches!(
        open.gov_to_gsv_with_hook(10_000.0, &measured_gov, f64::NAN, &custody, Some(&hook)),
        Err(QtyError::NonFiniteFloat {
            field: "gauge_pressure_psi"
        })
    ));

    // 3. IdealVol60 basis cannot produce a CustodyTicket or CustodyGrade delivery (INV-QTY-02).
    assert_eq!(
        open.gov_to_gsv_with_hook(10_000.0, &ideal_gov, 50.0, &custody, Some(&hook)),
        Err(QtyError::IdealVolumeNotConserved)
    );
    assert_eq!(
        open.gov_to_gsv_with_hook(10_000.0, &ideal_gov, 50.0, &custody, None),
        Err(QtyError::IdealVolumeNotConserved)
    );
    assert_eq!(
        open.gov_to_gsv_with_hook(
            10_000.0,
            &ideal_gov,
            50.0,
            &ReportingConvention::Internal,
            Some(&hook)
        ),
        Err(QtyError::IdealVolumeNotConserved)
    );
    let licensed_card = VcfRuleCard::new(
        "vcf:licensed-card",
        VcfCardGrade::LicensedCustodyTable,
        StdTemp::Std60F,
        0.00048,
        4.5e-6,
    )
    .unwrap();
    assert_eq!(
        licensed_card.gov_to_gsv_with_factors(10_000.0, &ideal_gov, 0.99, 1.00, &custody),
        Err(QtyError::IdealVolumeNotConserved)
    );

    // 4. ShrinkageCard rejects negative volumes and f64::MAX sum overflow cleanly.
    let shrink = ShrinkageCard::open_default(ShrinkageCardId::parse("shrink:edge").unwrap());
    assert!(matches!(
        shrink.blend(StdTemp::Std60F, -10.0, 80.0, 100.0, 30.0),
        Err(QtyError::InvalidDomain {
            field: "volumes",
            ..
        })
    ));
    assert!(matches!(
        shrink.shrinkage_fraction(f64::MAX, 80.0, f64::MAX, 30.0),
        Err(QtyError::NonFiniteFloat {
            field: "total_vol_bbl"
        })
    ));
}

/// At 60 F nothing is corrected, and the warmer the oil, the less of it there is at 60 F. No licensed table is needed for either, nor for the net volume.
#[test]
fn an_open_card_is_one_at_sixty_degrees_falls_with_heat_and_its_net_volume_leads_back() {
    let card = VcfRuleCard::new(
        "vcf:open:crude",
        VcfCardGrade::OpenEquation,
        StdTemp::Std60F,
        4.721e-4,
        0.0,
    )
    .unwrap();
    let observed = |fahrenheit| ObservedTemp::from_fahrenheit(fahrenheit).unwrap();
    let ctl = |fahrenheit| card.ctl(observed(fahrenheit)).unwrap();
    // The thermometer reads whole millikelvin and misses 60 F by up to 0.0009 F: 4.721e-4 x 0.0009 = 4.3e-7.
    assert!((ctl(60.0) - 1.0).abs() < 4.3e-7, "{}", ctl(60.0));
    let course: Vec<_> = (0..=40).map(|n| ctl(5.0 * f64::from(n))).collect();
    assert!(
        course.windows(2).all(|pair| pair[1] < pair[0]),
        "{course:?}"
    );
    // W-QTY-2: exp(-4.721e-4 x 20 x (1 + 0.8 x 4.721e-4 x 20)) = 0.99053, 99,800 bbl of it are 98,855, and 0.5 % less are 98,361.
    assert!((ctl(80.0) - 0.99053).abs() < 5e-6, "{}", ctl(80.0));
    let stage = VolumeStage::Gov {
        t_obs: observed(80.0),
    };
    let gross = VolumeBasis::new(stage, Ideality::Measured);
    let (gsv, standard) = card
        .gov_to_gsv(99_800.0, &gross, 0.0, &ReportingConvention::Internal)
        .unwrap();
    let (nsv, net) = VcfRuleCard::gsv_to_nsv(gsv, &standard, 0.005).unwrap();
    assert!((gsv - 98_855.0).abs() < 1.0, "{gsv}");
    assert!((nsv - 98_361.0).abs() < 1.0, "{nsv}");
    assert!((nsv / 0.995 - gsv).abs() < 1e-6);
    let std = StdTemp::Std60F;
    assert_eq!(
        (standard.stage, net.stage),
        (VolumeStage::Gsv { std }, VolumeStage::Nsv { std })
    );
    assert!(matches!(
        VcfRuleCard::gsv_to_nsv(nsv, &net, 0.005),
        Err(QtyError::StageTransitionIllegal { .. })
    ));
}
