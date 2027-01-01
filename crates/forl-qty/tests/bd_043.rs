//! BD-043 over the whole of `forl-qty`: W-QTY-1 to W-QTY-3 with planted defects and honest controls for their laws, a sale
//! from the tank to its invoice, and whatever takes two amounts against every pair of bases. What belongs to one part is
//! in `bd_043_1.rs` to `bd_043_3.rs`, and `scripts/e2e/bd_043_qty.py` says which test shows what the bead asks for.

mod support;

use forl_qty::*;
use forl_types::{CanonicalRecord, Refusal, SimTimeNs};
use std::collections::BTreeMap;
use std::num::NonZeroU64;
use support::{Site, TICKET, by_table, metered, open, over};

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

/// W-QTY-2 step by step. What the cards do besides is in `bd_044.rs`.
#[test]
fn w_qty_2_and_bd_044_volume_stages_vcf_and_custody_gate() {
    let t_obs = ObservedTemp::from_fahrenheit(90.0).unwrap();
    let measured = |stage| VolumeBasis::new(stage, Ideality::Measured);
    let tov = BasisVolumeAmount::new(100_000_000_000, measured(VolumeStage::Tov { t_obs }));
    let gov = to_gov(&tov, Amount::new(200_000_000)).unwrap();
    assert_eq!(gov.amount.value(), 99_800_000_000);
    assert_eq!(gov.basis, measured(VolumeStage::Gov { t_obs }));

    // Planted: a ticket by the public equation is refused, and by the site's own table it is written.
    let ticket = ReportingConvention::CustodyTicket { rounding: TICKET };
    let scope = TableScope::Production;
    let equation = open(StdTemp::Std60F);
    let public = to_gsv(&metered(&gov), &ticket, scope, &equation, None).unwrap();
    assert_eq!(public.refusal().map(|r| r.code().value()), Some(209));
    let site = Site::new("90\t850\t0\t0.9850\n");
    let delivered = by_table(&site, &gov).unwrap();
    assert_eq!(delivered.refusal(), None);
    let ticket = delivered.ticket(over(3, 1_000)).unwrap();
    let shown = [ticket.gsv(), ticket.nsv()].map(|e| e.rounded().amount.value());
    assert_eq!(shown, [98_303_000_000, 98_008_090_000]);

    // Planted: the factor twice.
    let twice = by_table(&site, ticket.gsv().rounded());
    let from_gsv = QtyError::StageTransitionIllegal {
        from: "GSV",
        to: "GSV",
    };
    assert_eq!(twice, Err(from_gsv));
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

    // A card has a name.
    let form = VcfForm::crude(0.0);
    let method = VcfMethod::PublicEquation { form };
    assert!(support::card("   ", method, StdTemp::Std60F).is_err());
}

fn code(error: &QtyError) -> u16 {
    Refusal::try_from(error).unwrap().code().value()
}

fn unit(id: &str) -> MeasureUnitId {
    MeasureUnitId::parse(id).unwrap()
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
    let water = over(3, 1_000);
    let std = StdTemp::Std60F;
    let volumes = |ctpl: &str| {
        let site = Site::new(&format!("90\t850\t0\t{ctpl}\n"));
        let ticket = by_table(&site, &gov).unwrap().ticket(water).unwrap();
        let stages = [VolumeStage::Gsv { std }, VolumeStage::Nsv { std }];
        for (event, stage) in [ticket.gsv(), ticket.nsv()].into_iter().zip(stages) {
            assert_eq!(event.rounded().basis, measured(stage));
            assert_eq!(event.rule(), TICKET);
            let read = RoundingEvent::<BasisVolumeAmount>::decode(&event.encode());
            assert_eq!(read.as_ref(), Ok(event));
        }
        ticket
    };
    let shown = |e: &RoundingEvent<BasisVolumeAmount>| (e.rounded().amount.value(), e.residual());

    let ticket = volumes("0.9850");
    assert_eq!(shown(ticket.gsv()), (98_303_000_000, over(0, 1)));
    assert_eq!(shown(ticket.nsv()), (98_008_090_000, over(1_000, 1)));
    let longer = volumes("0.98487");
    assert_eq!(shown(longer.gsv()), (98_290_030_000, over(-4_000, 1)));
    assert_eq!(shown(longer.nsv()), (97_995_160_000, over(-90, 1)));

    // At $71.235 a net barrel. The gross barrels of the same ticket have no cost.
    let (gross, net) = (ticket.gsv().rounded(), ticket.nsv().rounded());
    let price = dollars_a_barrel(71_235, &net.basis);
    let cost = price.cost(net.amount, Some(&net.basis)).unwrap();
    let cent = RoundingRule {
        granularity_minor: 1,
        at: RoundingPoint::Invoice,
        ..TICKET
    };
    let (money, event) = round_money(cent, &cost).unwrap();
    assert_eq!(money.minor, 698_160_629);
    assert_eq!(event.residual(), over(23, 200));
    let wrong = price.cost(gross.amount, Some(&gross.basis)).unwrap_err();
    assert_eq!(code(&wrong), 105);

    // A record that leaves out something else than the rounding did.
    let bytes = ticket.nsv().encode();
    let mut less = bytes.clone();
    let at = less.windows(16).rposition(|w| w == 1_000i128.to_le_bytes());
    less[at.unwrap()] ^= 1;
    let read = RoundingEvent::<BasisVolumeAmount>::decode(&less);
    assert_eq!(code(&read.unwrap_err()), 902);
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
