//! BD-044 acceptance tests: `IdealVol60` non-conserved accounting, `VcfRuleCard` + `ShrinkageCard`
//! (ORC-07 Jechura benchmark), `NonCustody` delivery without licensed API MPMS 11.1 tables,
//! registered `209 custody_grade_without_licensed_table` refusal, and rejection of bundled defaults.

use forl_qty::{
    CustodyStatus, IdealVol60Account, Ideality, LicensedTableHook, LicensedTableSource,
    ObservedTemp, QtyError, ReportingConvention, ShrinkageCard, StdTemp, VcfCardGrade, VcfRuleCard,
    VolumeBasis, VolumeStage,
};
use forl_types::Digest32;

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
    let card = ShrinkageCard::open_default("shrink:mpms-12-3:jechura");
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
    assert_eq!(
        basis.ideal,
        Ideality::ShrinkageCorrected {
            card: "shrink:mpms-12-3:jechura".into()
        }
    );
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
    let custody_req = ReportingConvention::CustodyTicket {
        rule_name: "API-MPMS-11.1-TKT-2026-001".into(),
    };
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
    let custody_req = ReportingConvention::CustodyTicket {
        rule_name: "API-MPMS-11.1-CA-2026-009".into(),
    };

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
