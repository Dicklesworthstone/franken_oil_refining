//! BD-044: a standard volume comes only by a card, it says whether it may stand on a custody ticket, and what is ideal is
//! never conserved (FE-01, INV-QTY-02 and INV-QTY-04; plan §14.9 and §20.5). The tables here are made up.

mod support;

use forl_qty::*;
use forl_types::{CanonicalRecord, Digest32, LicenceObligationId, Refusal, RightsLabel, SourceId};
use support::{Site, TICKET, by_table, card, limits, metered, open, over};

/// Worked out to 50 digits by `make_values.py` beside it, not by forl-qty.
const VALUES: &str = include_str!("../../../tests/fixtures/bd_044/values.tsv");
const BBL: i128 = 1_000_000;
const STD: StdTemp = StdTemp::Std60F;
const INSIDE: ReportingConvention = ReportingConvention::Internal;
const FOR_A_TICKET: ReportingConvention = ReportingConvention::CustodyTicket { rounding: TICKET };
/// To the micro-barrel.
const FINEST: RoundingRule = RoundingRule {
    mode: RoundingMode::HalfEven,
    granularity_minor: 1,
    at: RoundingPoint::Report,
};

fn rows(kind: &str) -> Vec<Vec<&'static str>> {
    let split = |l: &'static str| l.split('\t').collect::<Vec<_>>();
    let of_kind = |l: Vec<&'static str>| (l[0] == kind).then(|| l[1..].to_vec());
    let found: Vec<_> = VALUES.lines().map(split).filter_map(of_kind).collect();
    assert!(!found.is_empty(), "no {kind}");
    found
}

/// Code and exit of an error's refusal, printed for the end-to-end script.
fn refused<T: std::fmt::Debug>(case: &str, result: Result<T, QtyError>) -> (u16, u8) {
    said(case, &Refusal::try_from(&result.unwrap_err()).unwrap())
}

fn said(case: &str, refusal: &Refusal) -> (u16, u8) {
    let fix = format!("{:?}", refusal.fix());
    println!(
        "BD044-REFUSAL {{\"case\":{case:?},\"code\":{},\"key\":{:?},\"exit\":{},\"owner\":{:?},\"raised_by\":{:?},\"fix\":{:?},\"what\":{:?}}}",
        refusal.code().value(),
        refusal.key(),
        refusal.exit().value(),
        refusal.owner(),
        refusal.raised_by(),
        fix,
        refusal.what(),
    );
    (refusal.code().value(), refusal.exit().value())
}

fn invalid<T: std::fmt::Debug>(result: Result<T, QtyError>) -> bool {
    matches!(result, Err(QtyError::InvalidDomain { .. }))
}

fn at(fahrenheit: f64) -> ObservedTemp {
    ObservedTemp::from_fahrenheit(fahrenheit).unwrap()
}

fn volume(micro_bbl: i128, stage: VolumeStage) -> BasisVolumeAmount {
    BasisVolumeAmount::new(micro_bbl, VolumeBasis::new(stage, Ideality::Measured))
}

fn gov(bbl: i128, fahrenheit: f64) -> BasisVolumeAmount {
    let t_obs = at(fahrenheit);
    volume(bbl * BBL, VolumeStage::Gov { t_obs })
}

/// By the public equation alone.
fn by_equation(
    seen: &Observed,
    convention: &ReportingConvention,
) -> Result<StandardVolume, QtyError> {
    to_gsv(seen, convention, TableScope::Production, &open(STD), None)
}

fn missing(delivered: &StandardVolume, reason: NonCustodyReason) -> bool {
    *delivered.custody() == CustodyStatus::NonCustody { reason }
}

fn ideal(bbl: i128) -> IdealVol60Account {
    IdealVol60Account::new(Amount::new(bbl * BBL)).unwrap()
}

fn gravity(api: f64) -> Quantity<ApiGravityDim, NoBasis> {
    Quantity::new(api, MeasureUnitId::parse("api60").unwrap(), NoBasis).unwrap()
}

fn class(name: &str) -> StreamClass {
    StreamClass::parse(name).unwrap()
}

fn part(name: &str, volume: BasisVolumeAmount, api: f64) -> BlendPart {
    BlendPart {
        class: class(name),
        volume,
        gravity: gravity(api),
    }
}

fn shrink_limits(light: (f64, f64), gap: (f64, f64)) -> ValidityBox {
    let ranges = SHRINK_INPUTS.into_iter().zip([light, gap]);
    let ranges = ranges.map(|((input, unit), (from, to))| ValidRange::new(input, unit, from, to));
    ValidityBox::new(ranges.collect::<Result<_, _>>().unwrap()).unwrap()
}

fn shrinkage(method: ShrinkMethod, domain: ValidityBox) -> Result<ShrinkageCard, QtyError> {
    ShrinkageCard::new(
        ShrinkageCardId::parse("shrink:mpms-12-3").unwrap(),
        [class("natural_gasoline"), class("crude")],
        method,
        domain,
        StandardRef::new("FORL's plan", "2026", "§14.9, ORC-07").unwrap(),
    )
}

#[test]
fn ideal_vol60_sum_as_conserved_fails() {
    let sum = ideal(5_000).checked_add(ideal(95_000)).unwrap().volume();
    let conserved = sum.basis.require_conserved_account();
    assert_eq!(refused("an ideal sum as a balance", conserved), (101, 3));
    // Nor does it become a ticket on the way: the equation corrects it, and neither a ticket nor a table takes it.
    let t_obs = at(80.0);
    let basis = VolumeBasis::new(VolumeStage::Gov { t_obs }, Ideality::IdealVol60);
    let observed = metered(&BasisVolumeAmount::new(BBL, basis));
    assert!(by_equation(&observed, &INSIDE).is_ok());
    let ticket = by_equation(&observed, &FOR_A_TICKET);
    assert_eq!(refused("an ideal volume on a ticket", ticket), (101, 3));
    let site = Site::new("80\t850\t0\t0.99\n");
    let table = site.licensed();
    let by_table = to_gsv(
        &observed,
        &INSIDE,
        TableScope::Fixture,
        &open(STD),
        Some(&table),
    );
    assert_eq!(refused("an ideal volume by a table", by_table), (101, 3));
    // A balance is one of masses or moles. That it takes no volume is a test of the documentation.
    let mass = |mkg| Amount::<MilliKgVac>::new(mkg);
    let balance = |out: &[Amount<MilliKgVac>]| imbalance(&[mass(5), mass(7)], out).unwrap().value();
    assert_eq!(
        (balance(&[mass(12)]), balance(&[mass(4), mass(9)])),
        (0, -1)
    );
    let full = imbalance(&[mass(i128::MAX), mass(1)], &[]);
    assert_eq!(refused("a balance too large", full), (102, 3));
}

#[test]
fn ideal_vol60_extensive_sum_ok() {
    let sum = ideal(5_000).checked_add(ideal(95_000)).unwrap();
    assert_eq!(sum, ideal(100_000));
    let std = StdTemp::Std60F;
    let basis = VolumeBasis::new(VolumeStage::Gsv { std }, Ideality::IdealVol60);
    assert_eq!(sum.volume(), BasisVolumeAmount::new(100_000 * BBL, basis));
    assert!(invalid(IdealVol60Account::new(Amount::new(-1))));
    let most = IdealVol60Account::new(Amount::new(i128::MAX)).unwrap();
    let more = most.checked_add(ideal(1));
    assert_eq!(refused("an ideal sum too large", more), (102, 3));
}

#[test]
fn gsv_only_from_vcf_card() {
    let std = STD;
    let t_obs = at(80.0);
    let stages = [
        VolumeStage::Tov { t_obs },
        VolumeStage::Gsv { std },
        VolumeStage::Nsv { std },
    ];
    for stage in stages {
        let step = by_equation(&metered(&volume(BBL, stage)), &INSIDE);
        let case = format!("the card on a {}", stage.name());
        assert_eq!(refused(&case, step), (105, 3), "{case}");
    }
    let site = Site::new("80\t850\t0\t0.99\n");
    let observed = gov(100, 80.0);
    // Both say which card they came by, and at which standard temperature they stand.
    let open_one = by_equation(&metered(&observed), &INSIDE).unwrap();
    let licensed = by_table(&site, &observed).unwrap();
    assert_eq!(open_one.card(), open(STD).id());
    assert_eq!(licensed.card(), site.card.id());
    for delivered in [open_one, licensed] {
        assert_eq!(delivered.volume().basis.stage, VolumeStage::Gsv { std });
        assert_eq!(delivered.volume().basis.ideal, Ideality::Measured);
    }
    // Each input that the equation takes counts: a tank that has grown, and a liquid under pressure.
    let mut grown = metered(&observed);
    grown.shell = over(1_001, 1_000);
    let flat = by_equation(&metered(&observed), &INSIDE).unwrap();
    let more = by_equation(&grown, &INSIDE).unwrap();
    let ratio = flat.event().exact().checked_mul(grown.shell).unwrap();
    assert_eq!(more.event().exact(), ratio);
    assert_eq!((flat.shell(), more.shell()), (over(1, 1), grown.shell));
    // A shell a hundredth larger or smaller is the most that steel does.
    for (num, den, holds) in [
        (101, 100, true),
        (99, 100, true),
        (1_010_001, 1_000_000, false),
        (989_999, 1_000_000, false),
        (1_000, 1, false),
        (0, 1, false),
        (-1, 1, false),
    ] {
        grown.shell = over(num, den);
        let step = by_equation(&grown, &INSIDE);
        assert_eq!(
            (step.is_ok(), invalid(step)),
            (holds, !holds),
            "{num}/{den}"
        );
    }
    assert!(invalid(by_equation(&metered(&gov(-1, 80.0)), &INSIDE)));
}

#[test]
fn nsv_only_from_gsv_with_sw() {
    let std = STD;
    let t_obs = at(80.0);
    let sw = over(5, 1_000);
    let stages = [
        VolumeStage::Tov { t_obs },
        VolumeStage::Gov { t_obs },
        VolumeStage::Nsv { std },
    ];
    for stage in stages {
        let step = to_nsv(&volume(BBL, stage), sw, TICKET);
        let case = format!("sediment and water out of a {}", stage.name());
        assert_eq!(refused(&case, step), (105, 3), "{case}");
    }
    let gsv = volume(1_000 * BBL, VolumeStage::Gsv { std });
    let (nsv, event) = to_nsv(&gsv, sw, TICKET).unwrap();
    assert_eq!(nsv, volume(995 * BBL, VolumeStage::Nsv { std }));
    assert_eq!(event.residual(), over(0, 1));
    for wrong in [over(1, 1), over(-1, 100), over(3, 2)] {
        assert!(invalid(to_nsv(&gsv, wrong, TICKET)), "{wrong:?}");
    }
    let debt = volume(-1, VolumeStage::Gsv { std });
    assert!(invalid(to_nsv(&debt, sw, TICKET)));
}

#[test]
fn gsv_to_gsv_twice_refuses_105() {
    let site = Site::new("80\t850\t0\t0.99\n");
    let once = by_table(&site, &gov(100, 80.0)).unwrap();
    let from_gsv = QtyError::StageTransitionIllegal {
        from: "GSV",
        to: "GSV",
    };
    let again = by_table(&site, once.volume());
    assert_eq!(again, Err(from_gsv.clone()));
    assert_eq!(refused("the factor twice", again), (105, 3));
    let by_the_equation = by_equation(&metered(once.volume()), &INSIDE);
    assert_eq!(by_the_equation, Err(from_gsv));
    // A net volume has no second net volume either.
    let net = once.net(over(1, 100)).unwrap();
    assert_eq!(refused("the water twice", net.net(over(1, 100))), (105, 3));
}

#[test]
fn shrinkage_orc07_5000_into_95000_gives_99903() {
    let all = || shrink_limits((0.0, 100.0), (0.0, 120.0));
    let card = shrinkage(ShrinkMethod::PUBLISHED, all()).unwrap();
    let light = part("natural_gasoline", ideal(5_000).volume(), 86.5);
    let heavy = part("crude", ideal(95_000).volume(), 30.7);
    let blended = card.blend(&light, &heavy, FINEST).unwrap();
    let (kept, lost) = (blended.volume().amount.value(), blended.shrinkage().value());
    assert_eq!(kept + lost, 100_000 * BBL);
    assert_eq!((kept + BBL / 2) / BBL, 99_903, "{kept}");
    println!("BD044-DIGEST shrinkage {lost}");
    let by_card = Ideality::ShrinkageCorrected {
        card: card.id().clone(),
    };
    assert_eq!(blended.volume().basis.ideal, by_card);
    let conserved = blended.volume().basis.require_conserved_account();
    assert_eq!(conserved, Ok(()));
    // Rounded to a hundredth of a barrel, the same blend writes down what its rounding left out.
    let on_a_ticket = card.blend(&light, &heavy, TICKET).unwrap();
    let event = on_a_ticket.event();
    assert_eq!((event.rule(), blended.event().rule()), (TICKET, FINEST));
    assert_eq!(event.exact(), blended.event().exact());
    assert_eq!(event.rounded().amount.value() % 10_000, 0);
    let left_out = Rational::from_int(event.rounded().amount.value());
    let left_out = event.exact().checked_sub(left_out).unwrap();
    assert_eq!(event.residual(), left_out);
    assert_ne!(event.residual(), over(0, 1));

    // Against the values worked out elsewhere, on 100 million barrels, so that whole micro-barrels tell enough.
    let all_of_it = 100_000_000 * BBL;
    for row in rows("shrink") {
        let [percent, gap, wanted] = [0, 1, 2].map(|n| row[n].parse::<f64>().unwrap());
        let a = (percent * (all_of_it / 100) as f64) as i128;
        let std = STD;
        let gsv = |micro_bbl| volume(micro_bbl, VolumeStage::Gsv { std });
        let light = part("natural_gasoline", gsv(a), 20.0 + gap);
        let heavy = part("crude", gsv(all_of_it - a), 20.0);
        let blended = card.blend(&light, &heavy, FINEST).unwrap();
        let lost = blended.shrinkage().value();
        let wanted = wanted / 100.0 * all_of_it as f64;
        assert!(
            (lost as f64 - wanted).abs() <= 1.0 + 1e-11 * wanted,
            "{row:?}: {lost}"
        );
    }

    // Two standard temperatures, an observed volume, and nothing to blend.
    let std = StdTemp::Std15C;
    let metric = part("crude", volume(BBL, VolumeStage::Gsv { std }), 30.7);
    let mixed = card.blend(&light, &metric, FINEST);
    assert_eq!(
        refused("a blend at two standard temperatures", mixed),
        (105, 3)
    );
    let warm = part("natural_gasoline", gov(1, 80.0), 86.5);
    let observed = card.blend(&warm, &part("crude", gov(1, 80.0), 30.7), FINEST);
    assert_eq!(refused("a blend of observed volumes", observed), (105, 3));
    let none = |name, api| part(name, ideal(0).volume(), api);
    assert!(invalid(card.blend(
        &none("natural_gasoline", 86.5),
        &none("crude", 30.7),
        FINEST
    )));
    let debt = |name, api| part(name, volume(-BBL, VolumeStage::Gsv { std }), api);
    assert!(invalid(card.blend(
        &debt("natural_gasoline", 86.5),
        &debt("crude", 30.7),
        FINEST
    )));
}

#[test]
fn ctl_at_60f_is_one_and_monotone() {
    let one = Rational::from_int(1);
    let factor = |std, t_obs| {
        let observed = metered(&volume(BBL, VolumeStage::Gov { t_obs }));
        let delivered = to_gsv(&observed, &INSIDE, TableScope::Production, &open(std), None);
        delivered.unwrap().factor()
    };
    assert_eq!(factor(StdTemp::Std60F, at(60.0)), one);
    let fifteen = ObservedTemp::from_celsius(15.0).unwrap();
    assert_eq!(factor(StdTemp::Std15C, fifteen), one);
    let as_float = |r: Rational| r.num() as f64 / r.den().get() as f64;
    let course: Vec<_> = (0..=60)
        .map(|n| as_float(factor(STD, at(5.0 * f64::from(n)))))
        .collect();
    assert!(
        course.windows(2).all(|pair| pair[1] < pair[0]),
        "{course:?}"
    );

    // Each constant of the equation, both standard temperatures and the pressure, against 50 digits.
    let (mut compared, mut named) = (0, 0);
    for row in rows("ctpl") {
        let number = |n: usize| row[n].parse::<f64>().unwrap();
        let form = VcfForm {
            k0: number(0),
            k1: number(1),
            k2: number(2),
            shift_f: number(3),
            per_psi: number(4),
        };
        named +=
            usize::from([VcfForm::crude(number(4)), VcfForm::fuel_oil(number(4))].contains(&form));
        let std = if row[5] == "60F" {
            STD
        } else {
            StdTemp::Std15C
        };
        let card = card("vcf:open:test", VcfMethod::PublicEquation { form }, std).unwrap();
        let mut observed = metered(&gov(1, number(6)));
        let unit = MeasureUnitId::parse("kg/m3").unwrap();
        observed.density_60 = Quantity::new(number(7), unit, NoBasis).unwrap();
        observed.gauge_psi = number(8);
        let got = to_gsv(&observed, &INSIDE, TableScope::Production, &card, None);
        let got = as_float(got.unwrap().factor());
        assert!((got / number(9) - 1.0).abs() < 1e-14, "{row:?}: {got}");
        compared += 1;
    }
    // The two that have a name are among them, with and without pressure.
    assert_eq!([compared, named], [56, 42]);
}

/// 100,000 bbl in the tank at 80 °F, 200 of them water, oil of 850 kg/m³ and 0.5 % of sediment and water (§20.5).
#[test]
fn worked_example_20_5_public_equation_noncustody() {
    let t_obs = at(80.0);
    let tov = volume(100_000 * BBL, VolumeStage::Tov { t_obs });
    let gross = to_gov(&tov, Amount::new(200 * BBL)).unwrap();
    assert_eq!(gross, gov(99_800, 80.0));
    let delivered = by_equation(&metered(&gross), &INSIDE).unwrap();
    let net = delivered.net(over(5, 1_000)).unwrap();
    let whole = |v: &StandardVolume| (v.volume().amount.value() + BBL / 2) / BBL;
    assert_eq!((whole(&delivered), whole(&net)), (98_855, 98_361));
    // 80 °F are 299.817 K to the millikelvin, and the equation still takes them for 80.
    let [gsv, nsv] = [&delivered, &net].map(|v| v.volume().amount.value());
    assert_eq!((gsv, nsv), (98_855_060_000, 98_360_780_000));
    for volume in [&delivered, &net] {
        assert!(missing(volume, NonCustodyReason::LicensedTableMissing));
        assert_eq!(volume.refusal(), None);
        println!("BD044-DIGEST worked-example {:?}", volume.event().exact());
    }
    // The way back up, and water that the tank does not hold.
    assert_eq!(
        refused("the water out of a GOV", to_gov(&gross, Amount::new(0))),
        (105, 3)
    );
    for water in [-1, 100_001 * BBL] {
        assert!(invalid(to_gov(&tov, Amount::new(water))), "{water}");
    }
}

#[test]
fn custody_request_without_hook_refuses_209_and_delivers_noncustody() {
    let observed = metered(&gov(99_800, 80.0));
    let inside = by_equation(&observed, &INSIDE).unwrap();
    let asked = by_equation(&observed, &FOR_A_TICKET).unwrap();
    assert!(missing(&asked, NonCustodyReason::LicensedTableMissing));
    let refusal = asked.refusal().expect("a refusal comes with it");
    assert_eq!(said("a ticket without a table", refusal), (209, 3));
    assert_eq!(refusal.key(), "custody_grade_without_licensed_table");
    assert_eq!(refusal.raised_by(), "forl-qty");
    // The same number, and none of the two becomes a ticket. A net volume keeps the label.
    assert_eq!(asked.event(), inside.event());
    let net = asked.net(over(5, 1_000)).unwrap();
    assert_eq!(
        (net.custody(), net.refusal()),
        (asked.custody(), Some(refusal))
    );
    for volume in [asked, inside, net] {
        let ticket = volume.ticket(over(5, 1_000));
        assert_eq!(refused("a ticket of an open volume", ticket), (209, 3));
    }
}

#[test]
fn licensed_hook_with_user_bytes_gives_custody_grade() {
    // Columns of the table: °F, kg/m³, psi, factor. The temperature may be below zero.
    let site = Site::new(
        "80\t850\t0\t0.98500\n80\t850\t50\t0.98600\n80\t850.5\t0\t0.98700\n80\t610.20\t0\t0.98000\n-5.5\t850\t0\t1.03100\n",
    );
    let site = Site {
        card: VcfRuleCard::new(
            site.card.id().clone(),
            site.card.method().clone(),
            STD,
            {
                let mut ranges =
                    vec![ValidRange::new("temperature", "degF", -20.0, 300.0).unwrap()];
                let inside = limits(1_500.0);
                let kept = ["density_60", "gauge_pressure"].map(|name| inside.range(name).cloned());
                ranges.extend(kept.into_iter().flatten());
                ValidityBox::new(ranges).unwrap()
            },
            TICKET,
            site.card.source().clone(),
            RightsLabel::default(),
        )
        .unwrap(),
        ..site
    };
    let delivered = by_table(&site, &gov(99_800, 80.0)).unwrap();
    let grade = CustodyStatus::CustodyGrade {
        hook: site.receipt.hook.clone(),
        table: site.receipt.table,
        scope: TableScope::Fixture,
    };
    assert_eq!((delivered.custody(), delivered.refusal()), (&grade, None));
    assert_eq!(delivered.factor(), over(985, 1_000));
    assert_eq!(delivered.volume().amount.value(), 98_303 * BBL);
    // The other lines, each found by the input in which it differs.
    let mut other = metered(&gov(99_800, 80.0));
    other.gauge_psi = 50.0;
    let table = site.licensed();
    let factor = |seen: &Observed| {
        to_gsv(
            seen,
            &FOR_A_TICKET,
            TableScope::Fixture,
            &open(STD),
            Some(&table),
        )
        .unwrap()
        .factor()
    };
    assert_eq!(factor(&other), over(986, 1_000));
    other.gauge_psi = 0.0;
    // 0.6102 g/cm³ times 1,000 is a little less than 610.2 in an f64.
    for (density, wanted) in [(0.8505, 987), (0.6102, 980)] {
        let unit = MeasureUnitId::parse("g/cm3").unwrap();
        other.density_60 = Quantity::new(density, unit, NoBasis).unwrap();
        assert_eq!(factor(&other), over(wanted, 1_000), "{density}");
    }
    assert_eq!(factor(&metered(&gov(1, -5.5))), over(1_031, 1_000));
}

#[test]
fn licensed_hook_without_valid_receipt_is_noncustody_209() {
    let observed = gov(99_800, 80.0);
    let open_volume = by_equation(&metered(&observed), &INSIDE).unwrap();
    let good = || Site::new("80\t850\t0\t0.98500\n");
    assert!(by_table(&good(), &observed).unwrap().refusal().is_none());
    let mut cases = Vec::new();
    let mut wrong = |name, reason, spoil: fn(&mut Site)| {
        let mut site = good();
        spoil(&mut site);
        cases.push((name, reason, site));
    };
    wrong(
        "bytes changed after the receipt",
        NonCustodyReason::OtherBytes,
        |s| {
            let digit = s.table.len() - 2;
            s.table[digit] = b'1';
        },
    );
    wrong("no bytes", NonCustodyReason::OtherBytes, |s| {
        s.table.clear()
    });
    wrong("a receipt of nothing", NonCustodyReason::OtherBytes, |s| {
        s.receipt.table = Digest32::from_bytes([0; 32]);
    });
    wrong(
        "a receipt for another card",
        NonCustodyReason::ReceiptOfAnotherCard,
        |s| {
            s.receipt.card = VcfRuleId::parse("vcf:site:other").unwrap();
        },
    );
    wrong(
        "a receipt for another table",
        NonCustodyReason::ReceiptOfAnotherCard,
        |s| {
            s.receipt.hook = UserTableHookId::parse("site:other-table").unwrap();
        },
    );
    wrong(
        "a real receipt in a test",
        NonCustodyReason::ReceiptOfAnotherScope,
        |s| {
            s.receipt.scope = TableScope::Production;
        },
    );
    wrong(
        "a table for a card that goes by an equation",
        NonCustodyReason::CardNamesNoTable,
        |s| {
            s.card = open(STD);
            s.receipt.card = s.card.id().clone();
        },
    );
    for (name, reason, site) in cases {
        let delivered = by_table(&site, &observed).unwrap();
        assert!(
            missing(&delivered, reason),
            "{name}: {:?}",
            delivered.custody()
        );
        // The open card's number, and none of the table's licence on it.
        assert_eq!(delivered.event(), open_volume.event(), "{name}");
        assert!(delivered.rights().licences.is_empty(), "{name}");
        let refusal = delivered.refusal().unwrap();
        assert_eq!(said(name, refusal), (209, 3), "{name}");
        assert!(
            refusal.what().ends_with(&reason.to_string()),
            "{}",
            refusal.what()
        );
        assert!(delivered.ticket(over(5, 1_000)).is_err(), "{name}");
    }
}

/// Bytes that a receipt was issued for, and that are no table.
#[test]
fn a_table_that_cannot_be_read_gives_no_custody_grade() {
    let line = "80\t850\t0\t0.985\n";
    for wrong in [
        "80\t850\t0\n",
        "80\t850\t0\t0.985\t1\n",
        "80\t850\t0\t0.985",
        "80\t850\t0\t0.985\n\n",
        "80 850 0 0.985\n",
        "80\t850\t0\t9.85e-1\n",
        "80\t850\t0\t-0.985\n",
        "80\t850\t0\t0.000\n",
        "80\t850\t0\t0.\n",
        "80\t850\t0\t.985\n",
        "80\t850\t0\tNaN\n",
        "inf\t850\t0\t0.985\n",
        "80\t850\t-0\t0.985\n",
        // Finer than a card reads.
        "80.001\t850\t0\t0.985\n",
        "80\t850.0001\t0\t0.985\n",
        "80\t850\t0.0001\t0.985\n",
        "80\t850\t0\t0.9850000000000000000000000000000\n",
        // One line twice, and the same input written in another way.
        "80\t850\t0\t0.985\n80\t850\t0\t0.985\n",
        "80\t850\t0\t0.985\n80.0\t850.00\t0\t0.986\n",
    ] {
        let delivered = by_table(&Site::new(wrong), &gov(1, 80.0)).unwrap();
        assert!(missing(&delivered, NonCustodyReason::NoTable), "{wrong:?}");
    }
    let bytes = |head: &str| {
        let mut site = Site::new("");
        site.table = [head, line].concat().into_bytes();
        site.receipt.table = Digest32::of_content(&site.table);
        by_table(&site, &gov(1, 80.0)).unwrap()
    };
    let columns = "temperature_degF\tdensity_60_kg_m3\tgauge_psi\tctpl\n";
    assert!(
        bytes(&format!("forl.vcf_table.v1\n{columns}"))
            .refusal()
            .is_none()
    );
    for head in [
        "",
        columns,
        "forl.vcf_table.v1\n",
        &format!("forl.vcf_table.v2\n{columns}"),
    ] {
        assert!(missing(&bytes(head), NonCustodyReason::NoTable), "{head:?}");
    }
    let mut site = Site::new(line);
    site.table.push(0xff);
    site.table.push(b'\n');
    site.receipt.table = Digest32::of_content(&site.table);
    let delivered = by_table(&site, &gov(1, 80.0)).unwrap();
    assert!(missing(&delivered, NonCustodyReason::NoTable));
}

#[test]
fn default_table_never_substituted() {
    let observed = metered(&gov(99_800, 80.0));
    // forl-qty holds no table. That no run of a program looks for one is step 6 of scripts/e2e/bd_044_vcf_cards.sh.
    for scope in [TableScope::Production, TableScope::Fixture] {
        let alone = to_gsv(&observed, &FOR_A_TICKET, scope, &open(STD), None).unwrap();
        assert!(missing(&alone, NonCustodyReason::LicensedTableMissing));
    }
    // One that comes with the program, complete, and marked as one that no licence was bought for.
    let bundled = Site::new("80\t850\t0\t0.98500\n");
    let table = bundled.licensed();
    let real = |licensed: Option<&Licensed<'_>>| {
        to_gsv(
            &observed,
            &FOR_A_TICKET,
            TableScope::Production,
            &open(STD),
            licensed,
        )
    };
    let offered = real(Some(&table)).unwrap();
    assert!(missing(&offered, NonCustodyReason::ReceiptOfAnotherScope));
    let refusal = offered.refusal().unwrap();
    assert_eq!(
        said("a table that came with the program", refusal),
        (209, 3)
    );
    assert_ne!(offered.factor(), over(985, 1_000));
    assert_eq!(offered.event(), real(None).unwrap().event());
    // Honest: the operator's own table, with the receipt of a real one.
    let mut own = bundled;
    own.receipt.scope = TableScope::Production;
    let table = own.licensed();
    let delivered = real(Some(&table)).unwrap();
    assert_eq!(
        (delivered.factor(), delivered.refusal()),
        (over(985, 1_000), None)
    );
    let CustodyStatus::CustodyGrade { scope, .. } = delivered.custody() else {
        panic!("{:?}", delivered.custody());
    };
    assert_eq!(*scope, TableScope::Production);

    // Between two lines of a table there is nothing: neither the nearest line nor something in the middle.
    let site = Site::new("80\t850\t0\t0.98500\n82\t850\t0\t0.98400\n");
    let between = by_table(&site, &gov(99_800, 81.0)).unwrap();
    assert!(missing(&between, NonCustodyReason::NoSuchLine));
    let refusal = between.refusal().unwrap();
    assert_eq!(said("between two lines of the table", refusal), (209, 3));
}

#[test]
fn licensed_bytes_carry_rights_label_and_no_export_api() {
    let mut site = Site::new("80\t850\t0\t0.98765\n");
    let mut source = RightsLabel::default();
    source
        .sources
        .insert(SourceId::parse("SRC:SITE-01").unwrap());
    site.card = VcfRuleCard::new(
        site.card.id().clone(),
        site.card.method().clone(),
        STD,
        limits(1_500.0),
        TICKET,
        site.card.source().clone(),
        source.clone(),
    )
    .unwrap();
    let delivered = by_table(&site, &gov(99_800, 80.0)).unwrap();
    let mut wanted = source;
    let licence = LicenceObligationId::parse("lic:toy-table").unwrap();
    wanted.licences.insert(licence);
    assert_eq!(delivered.rights(), &wanted);
    assert_eq!(delivered.net(over(1, 100)).unwrap().rights(), &wanted);
    // The ticket carries them on, with the card and the factor.
    let ticket = delivered.clone().ticket(over(1, 100)).unwrap();
    assert_eq!(ticket.gross(), &delivered);
    assert_eq!(ticket.gross().rights(), &wanted);
    // What comes out names the table by its digest, and holds none of its bytes: neither as text nor as numbers.
    let shown = format!("{ticket:?}");
    assert!(shown.contains(&site.receipt.table.to_string()), "{shown}");
    let numbers = format!("{:?}", &site.table[..8]);
    for bytes in ["forl.vcf_table", numbers.trim_matches(['[', ']'])] {
        assert!(!shown.contains(bytes), "{shown}");
    }
}

#[test]
fn card_outside_validity_box_refuses_106() {
    let open_card = open(STD);
    let at_edge = [(0.0, 610.0, 0.0), (300.0, 1_075.0, 1_500.0)];
    let outside = [
        ("too cold", (-0.1, 850.0, 0.0)),
        ("too hot", (300.1, 850.0, 0.0)),
        ("too light", (80.0, 609.9, 0.0)),
        ("too heavy", (80.0, 1_075.1, 0.0)),
        ("less than no pressure", (80.0, 850.0, -0.1)),
        ("too much pressure", (80.0, 850.0, 1_500.1)),
    ];
    let seen = |(fahrenheit, density, gauge_psi): (f64, f64, f64)| {
        let mut seen = metered(&gov(1, fahrenheit));
        let unit = MeasureUnitId::parse("kg/m3").unwrap();
        seen.density_60 = Quantity::new(density, unit, NoBasis).unwrap();
        seen.gauge_psi = gauge_psi;
        seen
    };
    for inside in at_edge {
        assert!(by_equation(&seen(inside), &INSIDE).is_ok(), "{inside:?}");
    }
    let site = Site::new("80\t850\t0\t0.985\n");
    let table = site.licensed();
    for (case, inputs) in outside {
        let by_open = by_equation(&seen(inputs), &INSIDE);
        assert_eq!(refused(case, by_open), (106, 3), "{case}");
        let by_site = to_gsv(
            &seen(inputs),
            &FOR_A_TICKET,
            TableScope::Fixture,
            &open_card,
            Some(&table),
        );
        assert!(
            matches!(by_site, Err(QtyError::OutsideValidityBox { card, .. }) if card == "vcf:site:toy"),
            "{case}"
        );
    }
    let mut nowhere = metered(&gov(1, 80.0));
    nowhere.gauge_psi = f64::NAN;
    let refused_nan = by_equation(&nowhere, &INSIDE);
    assert!(matches!(refused_nan, Err(QtyError::NonFiniteFloat { .. })));

    // A blend: too much of the light one, a gap that is too wide, one that is heavier than the heavy one, another stream.
    let card = shrinkage(
        ShrinkMethod::PUBLISHED,
        shrink_limits((0.0, 21.0), (0.0, 60.0)),
    )
    .unwrap();
    let blend = |light: &str, bbl, api| {
        let light = part(light, ideal(bbl).volume(), api);
        card.blend(
            &light,
            &part("crude", ideal(100 - bbl).volume(), 30.0),
            FINEST,
        )
    };
    assert!(blend("natural_gasoline", 21, 90.0).is_ok());
    for (case, light, bbl, api) in [
        ("too much light oil", "natural_gasoline", 22, 90.0),
        ("too wide a gap", "natural_gasoline", 21, 90.1),
        ("the light one is the heavier", "natural_gasoline", 21, 29.9),
        ("a stream that the card is not for", "diluent", 21, 80.0),
    ] {
        assert_eq!(refused(case, blend(light, bbl, api)), (106, 3), "{case}");
    }
}

#[test]
fn rounding_event_written_at_custody_ticket() {
    let site = Site::new("80\t850\t0\t0.98487\n");
    let delivered = by_table(&site, &gov(99_800, 80.0)).unwrap();
    let ticket = delivered.clone().ticket(over(3, 1_000)).unwrap();
    let std = STD;
    // 98,290.026 and 97,995.15991 bbl, each to a hundredth. The net one follows from the gross one that is shown.
    let wanted = [
        (
            ticket.gsv(),
            VolumeStage::Gsv { std },
            98_290_030_000,
            -4_000,
        ),
        (ticket.nsv(), VolumeStage::Nsv { std }, 97_995_160_000, -90),
    ];
    for (event, stage, rounded, residual) in wanted {
        assert_eq!(event.rounded(), &volume(rounded, stage));
        assert_eq!(event.rule(), TICKET);
        assert_eq!(event.residual(), over(residual, 1));
        let read = RoundingEvent::<BasisVolumeAmount>::decode(&event.encode());
        assert_eq!(read.as_ref(), Ok(event));
        let digest = Digest32::of_content(&event.encode());
        println!("BD044-DIGEST ticket {} {digest}", stage.name());
    }
    assert_eq!(ticket.gross().custody(), delivered.custody());
    // The rule of the ticket is the one of the card.
    let coarse = ReportingConvention::CustodyTicket {
        rounding: RoundingRule {
            granularity_minor: 1_000_000,
            ..TICKET
        },
    };
    let table = site.licensed();
    let observed = metered(&gov(99_800, 80.0));
    let other = to_gsv(
        &observed,
        &coarse,
        TableScope::Fixture,
        &open(STD),
        Some(&table),
    );
    assert!(invalid(other));
    // Two cards at two standard temperatures are no pair, and only an equation stands in for a table.
    let metric = to_gsv(
        &observed,
        &INSIDE,
        TableScope::Fixture,
        &open(StdTemp::Std15C),
        Some(&table),
    );
    assert_eq!(
        refused("two cards at two standard temperatures", metric),
        (105, 3)
    );
    let no_equation = to_gsv(&observed, &INSIDE, TableScope::Fixture, &site.card, None);
    assert!(invalid(no_equation));
}

/// A card says what it reads, holds everywhere in its box, and names its source.
#[test]
fn a_card_that_cannot_hold_is_none() {
    assert!(invalid(ValidRange::new("temperature", "degF", 2.0, 1.0)));
    assert!(invalid(ValidRange::new(" ", "degF", 1.0, 2.0)));
    assert!(invalid(ValidRange::new("temperature", "", 1.0, 2.0)));
    let endless = ValidRange::new("temperature", "degF", 1.0, f64::INFINITY);
    assert!(matches!(endless, Err(QtyError::NonFiniteFloat { .. })));
    let range = |input, unit| ValidRange::new(input, unit, 600.0, 1_000.0).unwrap();
    assert!(invalid(ValidityBox::new(Vec::new())));
    assert!(invalid(ValidityBox::new(vec![
        range("a", "psi"),
        range("a", "psi")
    ])));
    let unsaid = limits(0.0).check("a card", "sulfur", 1.0);
    assert_eq!(
        refused("an input that the card does not name", unsaid),
        (106, 3)
    );
    for parts in [["", "2026", "§1"], ["a", " ", "§1"], ["a", "2026", ""]] {
        assert!(invalid(StandardRef::new(parts[0], parts[1], parts[2])));
    }

    let build = |form, ranges: Vec<ValidRange>| {
        VcfRuleCard::new(
            VcfRuleId::parse("vcf:open:test")?,
            VcfMethod::PublicEquation { form },
            STD,
            ValidityBox::new(ranges)?,
            TICKET,
            StandardRef::new("FORL's plan", "2026", "§20.5")?,
            RightsLabel::default(),
        )
    };
    let crude = VcfForm::crude(1e-6);
    let with = |at: usize, from, to| {
        let mut ends = [(1.0, 300.0), (600.0, 1_000.0), (0.0, 1_000.0)];
        ends[at] = (from, to);
        let range = |((input, unit), (from, to))| ValidRange::new(input, unit, from, to).unwrap();
        let ranges = VCF_INPUTS.into_iter().zip(ends);
        ranges.map(range).collect::<Vec<_>>()
    };
    let all = || with(0, 1.0, 300.0);
    assert!(build(crude, all()).is_ok());
    // Without a term for pressure there is none.
    assert!(invalid(build(VcfForm::crude(0.0), all())));
    assert!(build(VcfForm::crude(0.0), with(2, 0.0, 0.0)).is_ok());
    let mut more = all();
    more.push(range("sulfur", "pct"));
    let mut kelvin = all();
    kelvin[0] = range("temperature", "K");
    let mut other = all();
    other[0] = range("heat", "degF");
    for ranges in [all()[..2].to_vec(), more, kelvin, other] {
        assert!(invalid(build(crude, ranges.clone())), "{ranges:?}");
    }
    assert!(invalid(build(crude, with(1, 0.0, 900.0))));
    assert!(invalid(build(crude, with(2, -1.0, 900.0))));
    let form = |k0, k1, k2, per_psi| VcfForm {
        k0,
        k1,
        k2,
        shift_f: 0.0,
        per_psi,
    };
    // It shrinks with heat at the light end, at the heavy end, or only between 600 and 900 kg/m³.
    assert!(invalid(build(form(-1.0, 0.0, 0.0, 1e-6), all())));
    assert!(invalid(build(form(0.0, 1.0, -0.001_2, 1e-6), all())));
    let dip = form(1_120.0, -3.0, 0.002, 1e-6);
    assert!(build(dip, with(1, 400.0, 600.0)).is_ok());
    assert!(build(dip, with(1, 900.0, 1_000.0)).is_ok());
    assert!(invalid(build(dip, with(1, 600.0, 900.0))));
    // Where it is cold, one that grows so much would turn, and shrink when it warms up.
    let steep = form(4_000.0, 0.0, 0.0, 1e-6);
    assert!(build(steep, with(0, 30.0, 300.0)).is_ok());
    assert!(invalid(build(steep, all())));
    assert!(invalid(build(form(341.0, 0.0, 0.0, -1e-6), all())));
    assert!(invalid(build(form(341.0, 0.0, 0.0, 1e-3), all())));
    let nan = build(form(341.0, f64::NAN, 0.0, 1e-6), all());
    assert!(matches!(
        nan,
        Err(QtyError::NonFiniteFloat {
            field: "VcfForm.k1"
        })
    ));

    // A calibrated card is held to the same, and a licensed one rounds where the ticket is written.
    let fit = ClaimRef::parse("claim:site-fit").unwrap();
    let calibrated = |form| VcfMethod::Calibrated {
        form,
        fit: fit.clone(),
    };
    assert!(card("vcf:site:fit", calibrated(crude), STD).is_ok());
    assert!(invalid(card(
        "vcf:site:fit",
        calibrated(form(-1.0, 0.0, 0.0, 1e-6)),
        STD
    )));
    let hook = UserTableHookId::parse("site:toy-table").unwrap();
    let late = VcfRuleCard::new(
        VcfRuleId::parse("vcf:site:toy").unwrap(),
        VcfMethod::LicensedTableHook { hook },
        STD,
        limits(1_500.0),
        RoundingRule {
            at: RoundingPoint::Report,
            ..TICKET
        },
        StandardRef::new("FORL's plan", "2026", "§20.5").unwrap(),
        RightsLabel::default(),
    );
    assert!(invalid(late));

    let law = |coefficient, heavy_power, gap_power| ShrinkMethod::PowerLaw {
        coefficient,
        heavy_power,
        gap_power,
    };
    let whole = || shrink_limits((0.0, 100.0), (0.0, 120.0));
    for wrong in [law(0.0, 1.0, 1.0), law(1.0, -1.0, 1.0), law(1.0, 1.0, 0.0)] {
        assert!(invalid(shrinkage(wrong, whole())));
    }
    for (light, gap) in [
        ((-1.0, 9.0), (0.0, 9.0)),
        ((0.0, 101.0), (0.0, 9.0)),
        ((0.0, 9.0), (-1.0, 9.0)),
    ] {
        assert!(invalid(shrinkage(
            ShrinkMethod::PUBLISHED,
            shrink_limits(light, gap)
        )));
    }
    assert!(invalid(shrinkage(ShrinkMethod::PUBLISHED, limits(0.0))));
    // A law under which half of each would leave less than nothing.
    let greedy = shrinkage(law(1.0, 1.0, 1.0), whole()).unwrap();
    let half = |name, api| part(name, ideal(1).volume(), api);
    assert!(invalid(greedy.blend(
        &half("natural_gasoline", 80.0),
        &half("crude", 30.0),
        FINEST
    )));
}
