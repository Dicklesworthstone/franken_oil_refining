//! BD-043 over the whole of `forl-qty`: W-QTY-1 to W-QTY-3 with planted defects and honest controls for their laws, a sale
//! from the tank to its invoice, and whatever takes two amounts against every pair of bases. What belongs to one part is
//! in `bd_043_1.rs` to `bd_043_3.rs`, and `scripts/e2e/bd_043_qty.py` says which test shows what the bead asks for.

use forl_qty::*;
use forl_types::{CanonicalRecord, Refusal, SimTimeNs};
use std::collections::BTreeMap;
use std::num::{NonZeroU64, NonZeroU128};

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

fn code(error: &QtyError) -> u16 {
    Refusal::try_from(error).unwrap().code().value()
}

fn unit(id: &str) -> MeasureUnitId {
    MeasureUnitId::parse(id).unwrap()
}

fn over(num: i128, den: u128) -> Rational {
    Rational::new(num, NonZeroU128::new(den).unwrap())
}

fn dollars_a_barrel(tenths_of_a_cent: i128, basis: &VolumeBasis) -> UnitPrice {
    let usd = CurrencyId::parse("USD").unwrap();
    let ten = NonZeroU64::new(10).unwrap();
    UnitPrice::new(tenths_of_a_cent, ten, usd, unit("bbl"), Some(basis.clone())).unwrap()
}

/// W-QTY-2 as a ticket and as the sale that it settles. The numbers were worked out in exact fractions outside this crate.
#[test]
fn a_ticket_rounds_each_volume_once_and_its_invoice_is_exact_until_the_cent() {
    let t_obs = ObservedTemp::from_fahrenheit(90.0).unwrap();
    let measured = |stage| VolumeBasis::new(stage, Ideality::Measured);
    let gov = BasisVolumeAmount::new(99_800_000_000, measured(VolumeStage::Gov { t_obs }));
    let card = |grade| VcfRuleCard::new("vcf:site:11-1", grade, StdTemp::Std60F, 0.000_48, 0.0);
    let table = card(VcfCardGrade::LicensedCustodyTable).unwrap();
    // To a hundredth of a barrel.
    let rule = RoundingRule {
        granularity_minor: 10_000,
        ..TICKET
    };
    let water = over(3, 1_000);
    let std = StdTemp::Std60F;
    let volumes = |ctpl| {
        let ticket = table.custody_ticket(&gov, ctpl, water, rule).unwrap();
        let stages = [VolumeStage::Gsv { std }, VolumeStage::Nsv { std }];
        for (event, stage) in [&ticket.gsv, &ticket.nsv].into_iter().zip(stages) {
            assert_eq!(event.rounded().basis, measured(stage));
            assert_eq!(event.rule(), rule);
            let read = RoundingEvent::<BasisVolumeAmount>::decode(&event.encode());
            assert_eq!(read.as_ref(), Ok(event));
        }
        ticket
    };
    let shown = |e: &RoundingEvent<BasisVolumeAmount>| (e.rounded().amount.value(), e.residual());

    let ticket = volumes(over(9_850, 10_000));
    assert_eq!(shown(&ticket.gsv), (98_303_000_000, over(0, 1)));
    assert_eq!(shown(&ticket.nsv), (98_008_090_000, over(1_000, 1)));
    let longer = volumes(over(98_487, 100_000));
    assert_eq!(shown(&longer.gsv), (98_290_030_000, over(-4_000, 1)));
    assert_eq!(shown(&longer.nsv), (97_995_160_000, over(-90, 1)));

    // At $71.235 a net barrel. The gross barrels of the same ticket have no cost.
    let (gross, net) = (ticket.gsv.rounded(), ticket.nsv.rounded());
    let price = dollars_a_barrel(71_235, &net.basis);
    let cost = price.cost(net.amount, Some(&net.basis)).unwrap();
    let cent = RoundingRule {
        at: RoundingPoint::Invoice,
        ..TICKET
    };
    let (money, event) = round_money(cent, &cost).unwrap();
    assert_eq!(money.minor, 698_160_629);
    assert_eq!(event.residual(), over(23, 200));
    let wrong = price.cost(gross.amount, Some(&gross.basis)).unwrap_err();
    assert_eq!(code(&wrong), 105);

    // A record that leaves out something else than the rounding did.
    let bytes = ticket.nsv.encode();
    let mut less = bytes.clone();
    let at = less.windows(16).rposition(|w| w == 1_000i128.to_le_bytes());
    less[at.unwrap()] ^= 1;
    let read = RoundingEvent::<BasisVolumeAmount>::decode(&less);
    assert_eq!(code(&read.unwrap_err()), 902);

    let factor = over(9_850, 10_000);
    let open = card(VcfCardGrade::OpenEquation).unwrap();
    let refused = open.custody_ticket(&gov, factor, water, rule).unwrap_err();
    assert_eq!(code(&refused), 209);
    // The factors apply once: the ticket's own gross volume is no observed one.
    let again = table.custody_ticket(gross, factor, water, rule);
    let from_gsv = QtyError::StageTransitionIllegal {
        from: "GSV",
        to: "GSV",
    };
    assert_eq!(again, Err(from_gsv));
    let ideal = VolumeBasis::new(VolumeStage::Gov { t_obs }, Ideality::IdealVol60);
    let ideal = BasisVolumeAmount::new(1, ideal);
    let refused = table.custody_ticket(&ideal, factor, water, rule);
    assert_eq!(refused, Err(QtyError::IdealVolumeNotConserved));
    let debt = BasisVolumeAmount::new(-1, gov.basis.clone());
    let (none, all) = (over(0, 1), over(1, 1));
    for (gov, ctpl, sw, rule) in [
        (&gov, factor, water, cent),
        (&gov, none, water, rule),
        (&gov, factor, all, rule),
        (&gov, factor, over(-1, 9), rule),
        (&debt, factor, water, rule),
    ] {
        let refused = table.custody_ticket(gov, ctpl, sw, rule).unwrap_err();
        assert!(matches!(refused, QtyError::InvalidDomain { .. }));
    }
}

/// Every stage at two temperatures of its kind, and each with every ideality.
fn volume_bases() -> Vec<VolumeBasis> {
    let warm = [41.0, 90.0].map(|f| ObservedTemp::from_fahrenheit(f).unwrap());
    let card = ShrinkageCardId::parse("shrink:mpms-12-3").unwrap();
    let ideal = [
        Ideality::Measured,
        Ideality::IdealVol60,
        Ideality::ShrinkageCorrected { card },
    ];
    let observed = warm.map(|t_obs| [VolumeStage::Tov { t_obs }, VolumeStage::Gov { t_obs }]);
    let standard = [StdTemp::Std60F, StdTemp::Std15C]
        .map(|std| [VolumeStage::Gsv { std }, VolumeStage::Nsv { std }]);
    let stages = observed.into_iter().chain(standard).flatten();
    stages
        .flat_map(|stage| ideal.clone().map(|ideal| VolumeBasis::new(stage, ideal)))
        .collect()
}

/// Each of `all` against each: `tried` gives the outcome of everything that takes two amounts, and it has to be a refusal by
/// 105 exactly where the two bases differ. Gives back how many were refused, by name.
fn pairs<B: PartialEq + std::fmt::Debug>(
    all: &[B],
    mut tried: impl FnMut(&B, &B) -> Vec<(&'static str, Option<QtyError>)>,
) -> BTreeMap<&'static str, usize> {
    let mut refused = BTreeMap::new();
    for one in all {
        for two in all {
            for (what, error) in tried(one, two) {
                let found = error.as_ref().map(code);
                let wanted = (one != two).then_some(105);
                assert_eq!(found, wanted, "{what} of {one:?} and {two:?}: {error:?}");
                *refused.entry(what).or_default() += usize::from(one != two);
            }
        }
    }
    refused
}

#[test]
fn whatever_takes_two_amounts_refuses_two_bases() {
    // Amounts from 1 to 2^40, the same in every run.
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut amount = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        i128::from(state >> 24) + 1
    };
    let read = |value, basis: &VolumeBasis| {
        let method = MeasurementMethod {
            meter: MeterClass::Ultrasonic,
            calibration: None,
            bias_group: None,
        };
        let error = MeterError {
            random: Amount::new(1_000),
            bias: Amount::new(500),
            source: UncertaintyRef::parse("prover:2026-12").unwrap(),
        };
        VolumeReading::new(Amount::new(value), basis.clone(), method, error)
    };
    let volumes = pairs(&volume_bases(), |one, two| {
        let (x, y) = (amount(), amount());
        let whole = |v, basis: &VolumeBasis| BasisVolumeAmount::new(v, basis.clone());
        let float = |v: i128, basis: &VolumeBasis| {
            Quantity::<VolumeDim, _>::new(v as f64, unit("bbl"), basis.clone()).unwrap()
        };
        let price = dollars_a_barrel(x, one);
        let mut tried = vec![
            ("sum", whole(x, one).checked_add(&whole(y, two)).err()),
            ("float", float(x, one).checked_add(&float(y, two)).err()),
            (
                "cost",
                price.cost(Amount::<MicroBblUnit>::new(y), Some(two)).err(),
            ),
        ];
        // No meter reads an ideal volume.
        if let (Ok(a), Ok(b)) = (read(x, one), read(y, two)) {
            tried.push(("settle", reconcile(&a, &b).err()));
            tried.push(("total", metered_total(&[a, b]).err()));
        }
        tried
    });
    let (all, metered) = (24 * 23, 16 * 15);
    let wanted = [
        ("cost", all),
        ("float", all),
        ("settle", metered),
        ("sum", all),
        ("total", metered),
    ];
    assert_eq!(volumes, BTreeMap::from(wanted));

    fn blends<D: Dim, B: BasisTag>(all: &[B], tag: Additivity, id: &str) -> usize {
        let made =
            |value, basis: &B| Quantity::<D, B>::new(value, unit(id), basis.clone()).unwrap();
        let refused = pairs(all, |one, two| {
            let (a, b) = (made(2.0, one), made(3.0, two));
            vec![("blend", combine(&tag, &[(a, 1.0), (b, 2.0)], None).err())]
        });
        refused["blend"]
    }
    let air = |rho_air_kg_m3| MassMedium::InAir {
        rho_air_kg_m3,
        rho_weights_kg_m3: 8_000.0,
    };
    let media = [MassMedium::Vacuum, air(1.2), air(1.1)];
    let weighed = pairs(&media, |one, two| {
        let tons =
            |basis: &MassMedium| Quantity::<MassDim, _>::new(2.0, unit("t"), *basis).unwrap();
        vec![("sum", tons(one).checked_add(&tons(two)).err())]
    });
    assert_eq!(weighed["sum"], 6);
    let by_mass = Additivity::Extensive { by: ExtBy::Mass };
    assert_eq!(blends::<MassDim, _>(&media, by_mass, "t"), 6);
    let mean = Additivity::IntensiveWeighted {
        basis: WeightBasis::MassFraction,
    };
    let heats = [HeatingValueBasis::Hhv, HeatingValueBasis::Lhv];
    assert_eq!(blends::<HeatingValueDim, _>(&heats, mean, "MJ/kg"), 2);
}
