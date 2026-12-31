//! BD-043.2: the four legal volume stages and what must never mix (INV-QTY-01, -02 and -08), readings of two meters, and
//! the one encoding of a capacity (EDR C07).

use forl_qty::*;
use forl_types::{Digest32, KeyToken, Refusal, SimTimeNs, UtcInstant};
use std::marker::PhantomData;

/// Worked out field by field and in exact fractions by `make_records.py` beside it, not by forl-qty.
const RECORDS: &str = include_str!("../../../tests/fixtures/bd_043_2/records.tsv");
const DAY: i64 = 86_400_000_000_000;
const BBL: i128 = 1_000_000;
const STD: StdTemp = StdTemp::Std60F;
const AIR: MassMedium = MassMedium::InAir {
    rho_air_kg_m3: 1.2,
    rho_weights_kg_m3: 8_000.0,
};

/// The columns behind a kind and a name in `records.tsv`.
fn wanted(kind: &str, name: &str) -> Vec<&'static str> {
    let mut found = RECORDS
        .lines()
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|l| l[..2] == [kind, name]);
    let row = found.next().unwrap_or_else(|| panic!("no {kind} {name}"));
    assert!(found.next().is_none(), "{kind} {name} twice");
    row[2..].to_vec()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn bytes(hex: &str) -> Vec<u8> {
    let pair = |i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap();
    (0..hex.len()).step_by(2).map(pair).collect()
}

/// The refusal of an error, printed for the end-to-end script.
fn refused<T: std::fmt::Debug>(case: &str, result: Result<T, QtyError>) -> (u16, u8) {
    let refusal = Refusal::try_from(&result.unwrap_err()).unwrap();
    let fix = format!("{:?}", refusal.fix());
    println!(
        "BD0432-REFUSAL {{\"case\":{case:?},\"code\":{},\"key\":{:?},\"subcase\":{:?},\"class\":\"{:?}\",\"exit\":{},\"owner\":{:?},\"raised_by\":{:?},\"fix\":{:?},\"what\":{:?}}}",
        refusal.code().value(),
        refusal.key(),
        refusal.subcase().unwrap_or(""),
        refusal.class(),
        refusal.exit().value(),
        refusal.owner(),
        refusal.raised_by(),
        fix,
        refusal.what(),
    );
    (refusal.code().value(), refusal.exit().value())
}

fn unit(id: &str) -> MeasureUnitId {
    MeasureUnitId::parse(id).unwrap()
}

fn warm() -> ObservedTemp {
    ObservedTemp::from_fahrenheit(90.0).unwrap()
}

fn measured(stage: VolumeStage) -> VolumeBasis {
    VolumeBasis::new(stage, Ideality::Measured)
}

fn net() -> VolumeBasis {
    measured(VolumeStage::Nsv { std: STD })
}

fn card() -> ShrinkageCardId {
    ShrinkageCardId::parse("shrink:mpms-12-3").unwrap()
}

/// Every stage at every kind of temperature, with every ideality.
fn bases() -> Vec<VolumeBasis> {
    let cold = ObservedTemp::from_celsius(5.0).unwrap();
    let observed =
        [cold, warm()].map(|t_obs| [VolumeStage::Tov { t_obs }, VolumeStage::Gov { t_obs }]);
    let standard = [StdTemp::Std60F, StdTemp::Std15C]
        .map(|std| [VolumeStage::Gsv { std }, VolumeStage::Nsv { std }]);
    let ideal = [
        Ideality::IdealVol60,
        Ideality::Measured,
        Ideality::ShrinkageCorrected { card: card() },
    ];
    observed
        .into_iter()
        .chain(standard)
        .flatten()
        .flat_map(|stage| ideal.clone().map(|ideal| VolumeBasis::new(stage, ideal)))
        .collect()
}

/// The four states, each with the only temperature it can have. Another state, or another type of temperature in one of
/// these, does not compile (EDR C07).
const fn temperature_of(stage: VolumeStage) -> Result<ObservedTemp, StdTemp> {
    match stage {
        VolumeStage::Tov { t_obs } | VolumeStage::Gov { t_obs } => Ok(t_obs),
        VolumeStage::Gsv { std } | VolumeStage::Nsv { std } => Err(std),
    }
}

#[test]
fn a_stage_has_the_temperature_of_its_kind_and_no_other() {
    for basis in bases() {
        let gross = matches!(basis.stage.name(), "TOV" | "GOV");
        assert_eq!(temperature_of(basis.stage).is_ok(), gross, "{basis:?}");
        // Neither is stored: both follow from the stage.
        assert_eq!(matches!(basis.stage.temp(), TempBasis::Observed(_)), gross);
        let net = basis.stage.water() == WaterBasis::ExcludesFreeWaterAndSw;
        assert_eq!(net, basis.stage.name() == "NSV");
    }
}

#[test]
fn a_basis_has_one_encoding_and_reads_back() {
    let t_obs = warm();
    let gsv = VolumeStage::Gsv { std: STD };
    let canada = VolumeStage::Nsv {
        std: StdTemp::Std15C,
    };
    let shrunk = Ideality::ShrinkageCorrected { card: card() };
    let cases = [
        ("tov", measured(VolumeStage::Tov { t_obs })),
        ("gov", measured(VolumeStage::Gov { t_obs })),
        ("gsv", measured(gsv)),
        ("nsv", net()),
        ("nsv-15c", measured(canada)),
        ("gsv-ideal", VolumeBasis::new(gsv, Ideality::IdealVol60)),
        ("gsv-shrunk", VolumeBasis::new(gsv, shrunk)),
    ];
    let mut computed = String::new();
    for (name, basis) in cases {
        let encoded = hex(&basis.encode_basis());
        assert_eq!([encoded.as_str()], wanted("basis", name)[..], "{name}");
        computed += &encoded;
    }
    for (name, medium) in [("vacuum", MassMedium::Vacuum), ("air", AIR)] {
        let encoded = hex(&medium.encode_basis());
        assert_eq!([encoded.as_str()], wanted("medium", name)[..], "{name}");
        assert_eq!(MassMedium::decode_basis(&bytes(&encoded)), Ok(medium));
        computed += &encoded;
    }
    println!(
        "BD0432-DIGEST bases {}",
        Digest32::of_content(computed.as_bytes())
    );
    let all = bases();
    for basis in &all {
        let read = VolumeBasis::decode_basis(&basis.encode_basis());
        assert_eq!(read.as_ref(), Ok(basis));
        // A quantity carries it along.
        let volume = Quantity::<VolumeDim, _>::new(98_008.09, unit("bbl"), basis.clone()).unwrap();
        let read = Quantity::<VolumeDim, VolumeBasis>::decode(&volume.encode());
        assert_eq!(read, Ok(volume));
        let same = |other: &&VolumeBasis| other.encode_basis() == basis.encode_basis();
        assert_eq!(all.iter().filter(same).count(), 1, "{basis:?}");
    }
}

#[test]
fn a_contradictory_stage_does_not_decode() {
    for name in ["tov-standard", "nsv-observed"] {
        let record = bytes(wanted("basis", name)[0]);
        let read = VolumeBasis::decode_basis(&record);
        assert_eq!(refused(name, read), (105, 3));
        // Nor as the basis of a quantity.
        let good = Quantity::<VolumeDim, _>::new(1.0, unit("bbl"), net())
            .unwrap()
            .encode();
        let field = |basis: &[u8]| [&[basis.len() as u8][..], basis].concat();
        let tail = field(&net().encode_basis());
        let head = good.strip_suffix(&tail[..]).expect("the basis stands last");
        let planted = [head, &field(&record)].concat();
        let read = Quantity::<VolumeDim, VolumeBasis>::decode(&planted);
        assert_eq!(refused(name, read), (105, 3));
    }
    // Bytes that are no basis at all are another matter.
    let good = measured(VolumeStage::Gov { t_obs: warm() }).encode_basis();
    for at in 0..good.len() {
        let read = VolumeBasis::decode_basis(&good[..at]);
        assert_eq!(refused("cut", read), (902, 5), "cut at {at}");
    }
    let longer = [&good[..], &[0]].concat();
    let unknown = [&good[..1], b"XOV", &good[4..]].concat();
    for (case, planted) in [("longer", longer), ("no stage", unknown)] {
        let read = VolumeBasis::decode_basis(&planted);
        assert_eq!(refused(case, read), (902, 5));
    }
}

#[test]
fn the_unit_of_a_temperature_enters_the_digest() {
    let f = ObservedTemp::from_fahrenheit(20.0).unwrap();
    let c = ObservedTemp::from_celsius(20.0).unwrap();
    assert_eq!((f.millikelvin(), c.millikelvin()), (266_483, 293_150));
    let tov = |t_obs| measured(VolumeStage::Tov { t_obs }).encode_basis();
    assert_ne!(tov(f), tov(c));
    // Absolute zero is no temperature of a liquid.
    assert!(ObservedTemp::from_celsius(-273.15).is_err());
    assert!(ObservedTemp::from_celsius(f64::INFINITY).is_err());
}

#[test]
fn no_two_different_bases_enter_one_sum() {
    let all = bases();
    let bbl = |b: &VolumeBasis| Quantity::<VolumeDim, _>::new(100.0, unit("bbl"), b.clone());
    let (mut alike, mut apart) = (0, 0);
    for one in &all {
        for two in &all {
            let exact = BasisVolumeAmount::new(1, one.clone())
                .checked_add(&BasisVolumeAmount::new(2, two.clone()));
            let float = bbl(one).unwrap().checked_add(&bbl(two).unwrap());
            if one == two {
                assert_eq!(exact.unwrap().amount.value(), 3);
                assert_eq!(float.unwrap().value(), 200.0);
                alike += 1;
                continue;
            }
            for error in [exact.unwrap_err(), float.unwrap_err()] {
                let refusal = Refusal::try_from(&error).unwrap();
                assert_eq!(refusal.code().value(), 105, "{one:?} and {two:?}");
                // Both bases can be read in it.
                for basis in [one, two] {
                    let shown = refusal.what().contains(&format!("{basis:?}"));
                    assert!(shown, "{}", refusal.what());
                }
            }
            apart += 1;
        }
    }
    assert_eq!((alike, apart), (24, 24 * 23));
}

#[test]
fn a_stage_moves_forward_and_only_by_its_own_step() {
    let grade = VcfCardGrade::OpenEquation;
    let open = VcfRuleCard::new("vcf:open:crude", grade, STD, 0.000_48, 0.0).unwrap();
    let inside = ReportingConvention::Internal;
    let to_gsv =
        |bbl, basis: &VolumeBasis| open.gov_to_gsv_with_factors(bbl, basis, 0.985, 1.0, &inside);
    // W-QTY-2: 100,000 bbl at 90 °F, 200 of water, the factors 0.9850 and 1.0000, 0.30 % of sediment and water.
    let tov = measured(VolumeStage::Tov { t_obs: warm() });
    let (gov, gov_basis) = VcfRuleCard::tov_to_gov(100_000.0, &tov, 200.0).unwrap();
    let (gsv, gsv_basis) = to_gsv(gov, &gov_basis).unwrap();
    let (nsv, nsv_basis) = VcfRuleCard::gsv_to_nsv(gsv, &gsv_basis, 0.003).unwrap();
    assert_eq!((gov, gsv), (99_800.0, 98_303.0));
    assert!((nsv - 98_008.091).abs() < 1e-6, "{nsv}");
    println!("BD0432-DIGEST w-qty-2 {:016x}", nsv.to_bits());
    let line = [&tov, &gov_basis, &gsv_basis, &nsv_basis];
    let names = line.map(|b| b.stage.name());
    assert_eq!(names, ["TOV", "GOV", "GSV", "NSV"]);
    for (at, basis) in line.into_iter().enumerate() {
        let steps = [
            VcfRuleCard::tov_to_gov(1.0, basis, 0.0).map(|_| ()),
            to_gsv(1.0, basis).map(|_| ()),
            VcfRuleCard::gsv_to_nsv(1.0, basis, 0.0).map(|_| ()),
        ];
        for (from, step) in steps.into_iter().enumerate() {
            if from == at {
                assert_eq!(step, Ok(()));
            } else {
                // The factor twice (GSV to GSV) and a net volume taken for a gross one are among these.
                let case = format!("the step from {} on {}", names[from], names[at]);
                assert_eq!(refused(&case, step), (105, 3), "{case}");
            }
        }
    }
}

fn read_on(
    basis: VolumeBasis,
    [amount, random, bias]: [i128; 3],
    meter: MeterClass,
    group: Option<&str>,
) -> Result<VolumeReading, QtyError> {
    let method = MeasurementMethod {
        meter,
        calibration: None,
        bias_group: group.map(|id| BiasGroupId::parse(id).unwrap()),
    };
    let error = MeterError {
        random: Amount::new(random),
        bias: Amount::new(bias),
        source: UncertaintyRef::parse("prover:2026-12").unwrap(),
    };
    VolumeReading::new(Amount::new(amount), basis, method, error)
}

fn turbine(amount: i128, group: Option<&str>) -> VolumeReading {
    let numbers = [amount, 40 * BBL, 120 * BBL];
    read_on(net(), numbers, MeterClass::Turbine, group).unwrap()
}

/// The amount exactly, and the deviation to the last few bits, as `records.tsv` has them.
fn settles(kind: &str, name: &str, amount: Amount<MicroBblUnit>, sigma: f64) {
    let row = wanted(kind, name);
    assert_eq!(amount.value().to_string(), row[0], "{name}");
    let exact: f64 = row[1].parse().unwrap();
    assert!((sigma / exact - 1.0).abs() < 1e-14, "{name}: {sigma}");
    let bits = sigma.to_bits();
    println!("BD0432-DIGEST {name} {} {bits:016x}", amount.value());
}

/// Two readings settle as `records.tsv` has it, and the order of the two decides nothing.
fn settled(name: &str, one: &VolumeReading, two: &VolumeReading) -> Reconciled {
    let there = reconcile(one, two).unwrap();
    settles("reconcile", name, there.amount, there.sigma);
    let [first, second] = there.weights;
    assert_eq!(first + second, 1.0, "{name}");
    assert!(first >= 0.0 && second >= 0.0, "{name}");
    let back = Reconciled {
        weights: [second, first],
        ..there.clone()
    };
    assert_eq!(reconcile(two, one), Ok(back), "{name}");
    assert_eq!(&there.basis, one.basis(), "nothing was converted");
    there
}

fn coriolis() -> VolumeReading {
    let numbers = [97_950_000_001, 30 * BBL, 80 * BBL];
    read_on(net(), numbers, MeterClass::Coriolis, Some("meter:c-101")).unwrap()
}

#[test]
fn a_turbine_and_a_coriolis_settle_one_volume_by_their_errors() {
    let one = turbine(98_008_090_000, Some("meter:t-101"));
    let there = settled("turbine-coriolis", &one, &coriolis());
    // The better meter counts for more.
    assert!(there.weights[1] > 0.68 && there.weights[0] > 0.31);
    // 58 barrels apart, and the difference has a deviation of 153.
    assert!((there.gap - 0.380_56).abs() < 1e-4, "{}", there.gap);
}

#[test]
fn a_shared_bias_does_not_average_out() {
    let (first, second) = (98_008_090_000, 97_990_000_000);
    let one = Some("meter:t-101");
    let twice = settled("turbine-twice", &turbine(first, one), &turbine(second, one));
    // Two meters, and readings that name no group, are independent.
    for (a, b) in [(one, Some("meter:t-102")), (one, None), (None, None)] {
        let apart = settled(
            "turbine-twice-apart",
            &turbine(first, a),
            &turbine(second, b),
        );
        assert!(apart.sigma < 0.75 * twice.sigma);
    }
    // The formula gives the second reading a weight of -0.50 here. It counts for nothing instead.
    let on_one = |numbers| read_on(net(), numbers, MeterClass::Turbine, one).unwrap();
    let noisy = on_one([second, 90 * BBL, 200 * BBL]);
    let there = settled("turbine-noisy", &turbine(first, one), &noisy);
    assert_eq!(there.weights, [1.0, 0.0]);
    // The same amount twice: the errors alone tell the readings apart.
    settled(
        "one-amount",
        &turbine(first, one),
        &on_one([first, 50 * BBL, 120 * BBL]),
    );
}

#[test]
fn a_bias_far_above_the_random_errors_does_not_cancel() {
    let on_one = |numbers| {
        let group = Some("meter:t-101");
        read_on(net(), numbers, MeterClass::Turbine, group).unwrap()
    };
    let first = 98_008_090_000;
    for (name, one, two) in [
        (
            "bias-dwarfs",
            [first, 1, 120 * BBL],
            [first + 10, 3, 120 * BBL],
        ),
        (
            "bias-dwarfs-both",
            [first, 1, 120 * BBL],
            [first + 10, 1, 120 * BBL],
        ),
        (
            "biases-nearly-alike",
            [first, 1, 3_504_512_655],
            [first + 1_000, 1, 3_504_512_721],
        ),
    ] {
        settled(name, &on_one(one), &on_one(two));
    }
}

#[test]
fn a_month_of_one_meter_keeps_its_bias() {
    let month = |group: fn(i128) -> Option<&'static str>| {
        let day = |d| turbine(98_000 * BBL + d, group(d));
        let days: Vec<VolumeReading> = (0..30).map(day).collect();
        metered_total(&days).unwrap()
    };
    let one = month(|_| Some("meter:t-101"));
    settles("total", "one-meter", one.amount, one.sigma);
    let two = month(|d| Some(if d < 10 { "meter:t-101" } else { "meter:t-102" }));
    settles("total", "two-meters", two.amount, two.sigma);
    let all = month(|_| None);
    settles("total", "thirty-meters", all.amount, all.sigma);
    assert_eq!([one.amount, two.amount], [all.amount; 2]);
    assert!(metered_total(&[]).is_err());
}

#[test]
fn readings_combine_on_one_basis_and_never_an_ideal_one() {
    let read = |basis, numbers| read_on(basis, numbers, MeterClass::Coriolis, None);
    let plain = [98_000 * BBL, BBL, BBL];
    let good = read(net(), plain).unwrap();
    let gross = VolumeStage::Gsv { std: STD };
    let canada = VolumeStage::Nsv {
        std: StdTemp::Std15C,
    };
    for stage in [gross, canada] {
        let other = read(measured(stage), plain).unwrap();
        let settled = reconcile(&good, &other);
        assert_eq!(refused("two readings", settled), (105, 3));
        let total = metered_total(&[good.clone(), other]);
        assert_eq!(refused("a total", total), (105, 3));
    }
    // INV-QTY-02: no meter ever read a sum of ideal volumes, and nothing settles against it.
    let ideal = VolumeBasis::new(gross, Ideality::IdealVol60);
    assert_eq!(refused("ideal", read(ideal.clone(), plain)), (101, 3));
    let closure = ideal.require_conserved_account();
    assert_eq!(refused("ideal", closure), (101, 3));
    // A meter without a random error, and a negative deviation.
    for numbers in [[BBL, 0, 1], [BBL, -1, 1], [BBL, 1, -1]] {
        assert!(read(net(), numbers).is_err(), "{numbers:?}");
    }
    // A volume that an f64 cannot hold, and two that lie so far apart.
    let vast = read(net(), [1 << 54, 1, 1]);
    assert_eq!(refused("vast", vast), (102, 3));
    let far = [1 << 53, -(1 << 53)].map(|amount| read(net(), [amount, 1, 1]).unwrap());
    assert_eq!(refused("far", reconcile(&far[0], &far[1])), (102, 3));
}

/// The case that G-QTY-01 asks of a volume basis: a turbine's barrels and a Coriolis meter's, both net at 60 °F, settle
/// one volume and add up. `basis_of` is the basis that the readings would have.
fn two_meters_agree<B: BasisTag>(basis_of: fn(&VolumeReading) -> B) -> bool {
    let readings = [turbine(98_008_090_000, Some("meter:t-101")), coriolis()];
    let [one, two] = readings.each_ref().map(|reading| {
        let bbl = reading.amount().value() as f64 / BBL as f64;
        Quantity::<VolumeDim, B>::new(bbl, unit("bbl"), basis_of(reading)).unwrap()
    });
    let settles = one.basis().require_same(two.basis(), "two meters").is_ok()
        && reconcile(&readings[0], &readings[1]).is_ok();
    settles && one.checked_add(&two).is_ok()
}

#[test]
fn a_basis_that_carries_the_meter_fails_the_case() {
    /// The planted fault: the meter as a part of the basis.
    #[derive(Clone, Debug, PartialEq, Eq)]
    struct Carries(VolumeBasis, MeterClass);
    impl BasisTag for Carries {
        fn encode_basis(&self) -> Vec<u8> {
            self.0.encode_basis()
        }
        fn decode_basis(bytes: &[u8]) -> Result<Self, QtyError> {
            Ok(Self(VolumeBasis::decode_basis(bytes)?, MeterClass::Turbine))
        }
    }
    let honest = two_meters_agree(|reading| reading.basis().clone());
    let planted =
        two_meters_agree(|reading| Carries(reading.basis().clone(), reading.method().meter));
    println!("BD0432-CASE {{\"honest\":{honest},\"planted\":{planted}}}");
    assert!(honest && !planted);
}

#[test]
fn a_permitted_stream_day_capacity_has_one_encoding() {
    use CapacityDenominator::{CalendarDay, StreamDay};
    let capacity = |per, status, window| {
        let basis = CapacityBasis::new(per, status, window).unwrap();
        Capacity::new(Amount::new(50_000 * BBL), basis).unwrap()
    };
    let permit = PermitRef::parse("permit:tceq-46534").unwrap();
    let permitted = capacity(StreamDay, CapacityStatus::Permitted { permit }, None);
    let month = Some((SimTimeNs(0), SimTimeNs(30 * DAY)));
    let shown = capacity(CalendarDay, CapacityStatus::Demonstrated, month);
    let word = |s: &str| KeyToken::parse(s).unwrap();
    for (name, capacity, other) in [
        ("permitted-bsd", &permitted, CalendarDay),
        ("demonstrated-bcd", &shown, StreamDay),
    ] {
        let encoded = capacity.encode();
        let row = wanted("capacity", name);
        assert_eq!([hex(&encoded).as_str()], row[..], "{name}");
        assert_eq!(Capacity::decode(&encoded).as_ref(), Ok(capacity));
        println!("BD0432-DIGEST {name} {}", Digest32::of_content(&encoded));
        // Through the published form and back: the same bytes.
        let source = word("SRC:EIA-06");
        let tuple = DatedCapacityTuple::of(capacity, word("CDU"), source, UtcInstant(0));
        let again = tuple.capacity(capacity.basis().clone()).unwrap();
        assert_eq!(again.encode(), encoded);
        // It stands in the column of its own day. The other is empty, and nothing fills it.
        assert_eq!(tuple.column(other), None);
        let asked = CapacityBasis::new(other, CapacityStatus::Nameplate, None).unwrap();
        assert_eq!(refused("empty column", tuple.capacity(asked)), (105, 3));
    }
    // No unit says which day is meant: that would be a second encoding.
    for unit in ["bbl/sd", "bbl/cd", "bsd", "bcd"] {
        assert!(MeasureUnitId::parse(unit).is_err(), "{unit}");
    }
    let counted = unit(MicroBblPerDay::UNIT_NAME);
    assert_eq!(counted.row().counted_by, Some("MicroBblPerDay"));
}

#[test]
fn a_capacity_that_does_not_hold_is_refused() {
    let basis = |status, window| CapacityBasis::new(CapacityDenominator::StreamDay, status, window);
    assert!(basis(CapacityStatus::Demonstrated, None).is_err());
    let backwards = Some((SimTimeNs(DAY), SimTimeNs(0)));
    assert!(basis(CapacityStatus::Demonstrated, backwards).is_err());
    let plain = basis(CapacityStatus::Nameplate, None).unwrap();
    assert!(Capacity::new(Amount::new(-1), plain).is_err());
    // The same in bytes: each field of a good record is exchanged for a bad one.
    let record = |at: usize, new: &[u8]| -> Vec<u8> {
        let seven = 7_i128.to_le_bytes();
        let mut fields: [&[u8]; 7] = [
            b"forl.qty.capacity.v1",
            &seven,
            b"ubbl/d",
            b"stream_day",
            b"nameplate",
            b"",
            b"",
        ];
        fields[at] = new;
        let coded = fields.map(|f| [&[f.len() as u8][..], f].concat());
        coded.concat()
    };
    assert!(Capacity::decode(&record(4, b"operable")).is_ok());
    let window = |a: i64, b: i64| [a.to_le_bytes(), b.to_le_bytes()].concat();
    for (at, bad) in [
        (0, b"forl.qty.capacity.v2".to_vec()),
        (1, (-7_i128).to_le_bytes().to_vec()),
        (1, 7_i64.to_le_bytes().to_vec()),
        (2, b"bbl/d".to_vec()),
        (3, b"day".to_vec()),
        (4, b"demonstrated".to_vec()),
        (4, b"permitted".to_vec()),
        (4, b"idle".to_vec()),
        (5, b"permit:none-asked".to_vec()),
        (6, window(DAY, 0)),
        (6, window(0, DAY)[..12].to_vec()),
        (6, [window(0, DAY), vec![0]].concat()),
        (6, vec![0; 3]),
    ] {
        let read = Capacity::decode(&record(at, &bad));
        let got = refused("capacity record", read);
        assert_eq!(got, (902, 5), "field {at}: {bad:?}");
    }
    let longer = [record(4, b"operable"), vec![0]].concat();
    let read = Capacity::decode(&longer);
    assert_eq!(refused("capacity record", read), (902, 5));
}

#[test]
fn a_mass_in_air_and_one_in_vacuum_never_mix() {
    let mass = |value, medium| Quantity::<MassDim, _>::new(value, unit("t"), medium).unwrap();
    let liquid = Quantity::<DensityDim>::new(0.85, unit("g/cm3"), NoBasis).unwrap();
    let weighed = mass(1_000.0, AIR);
    // W-QTY-3: 0.13 % more than the scale says.
    let real = weighed.in_vacuum(&liquid).unwrap();
    assert!((real.value() - 1_001.263_4).abs() < 1e-3, "{real:?}");
    println!("BD0432-DIGEST w-qty-3 {:016x}", real.value().to_bits());
    assert_eq!(
        (real.basis(), real.unit()),
        (&MassMedium::Vacuum, &unit("t"))
    );
    let sum = weighed.checked_add(&real);
    assert_eq!(refused("air and vacuum", sum), (105, 3));
    assert_eq!(refused("vacuum again", real.in_vacuum(&liquid)), (105, 3));
    let in_air = |rho_air_kg_m3| MassMedium::InAir {
        rho_air_kg_m3,
        rho_weights_kg_m3: 8_000.0,
    };
    let sum = weighed.checked_add(&mass(1.0, in_air(1.0)));
    assert_eq!(refused("other air", sum), (105, 3));
    assert_eq!(weighed.checked_add(&weighed), Ok(mass(2_000.0, AIR)));
    // No air at all has one encoding, whatever the sign of its zero.
    assert_eq!(in_air(-0.0).encode_basis(), in_air(0.0).encode_basis());
    let mut signed = in_air(0.0).encode_basis();
    signed[15] = 0x80;
    assert_eq!(
        refused("minus zero", MassMedium::decode_basis(&signed)),
        (902, 5)
    );
    // Air as heavy as the weights is no air, in bytes too.
    for rho in [8_000.0, -1.0, f64::NAN] {
        let made = Quantity::<MassDim, _>::new(1.0, unit("t"), in_air(rho));
        assert!(made.is_err(), "{rho}");
        assert!(mass_in_air_to_vacuum(1.0, in_air(rho), 850.0).is_err());
        let read = MassMedium::decode_basis(&in_air(rho).encode_basis());
        assert_eq!(refused("no air", read), (902, 5));
    }
}

#[test]
fn higher_and_lower_heating_values_never_mix() {
    let heat = |basis| Quantity::<HeatingValueDim, _>::new(50.0, unit("MJ/kg"), basis).unwrap();
    let high = heat(HeatingValueBasis::Hhv);
    let low = heat(HeatingValueBasis::Lhv);
    let mean = Additivity::IntensiveWeighted {
        basis: WeightBasis::MassFraction,
    };
    let blend = combine(&mean, &[(high.clone(), 1.0), (low.clone(), 1.0)], None);
    assert_eq!(refused("hhv and lhv", blend), (105, 3));
    for value in [high, low] {
        let read = Quantity::<HeatingValueDim, HeatingValueBasis>::decode(&value.encode());
        assert_eq!(read, Ok(value));
    }
    let read = HeatingValueBasis::decode_basis(b"HHV");
    assert_eq!(refused("no heating value", read), (902, 5));
}

#[test]
fn no_axis_has_a_default() {
    // An inherent constant that holds for `T: Default` hides the trait's, which holds for every type.
    trait Without {
        const DEFAULT: bool = false;
    }
    struct Probe<T>(PhantomData<T>);
    impl<T> Without for Probe<T> {}
    impl<T: Default> Probe<T> {
        const DEFAULT: bool = true;
    }
    let found = [
        ("a number, to show that it works", Probe::<u8>::DEFAULT),
        ("VolumeStage", Probe::<VolumeStage>::DEFAULT),
        ("ObservedTemp", Probe::<ObservedTemp>::DEFAULT),
        ("StdTemp", Probe::<StdTemp>::DEFAULT),
        ("Ideality", Probe::<Ideality>::DEFAULT),
        ("MeterClass", Probe::<MeterClass>::DEFAULT),
        ("MeasurementMethod", Probe::<MeasurementMethod>::DEFAULT),
        ("MeterError", Probe::<MeterError>::DEFAULT),
        ("ReportingConvention", Probe::<ReportingConvention>::DEFAULT),
        ("CapacityDenominator", Probe::<CapacityDenominator>::DEFAULT),
        ("CapacityStatus", Probe::<CapacityStatus>::DEFAULT),
    ];
    let with: Vec<_> = found.iter().filter(|(_, has)| *has).collect();
    assert_eq!(with.len(), 1, "{with:?}");
    assert!(found[0].1);
}
