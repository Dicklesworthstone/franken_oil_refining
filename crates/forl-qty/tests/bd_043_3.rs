//! BD-043.3: exact amounts and element ledgers that never wrap (INV-QTY-06), money that is rounded only where a rule says
//! so (INV-QTY-07), and failure frequencies that are no probabilities (§21.7). Lint L-6 is tested in xtask's `bd_043_l6`.

use forl_qty::*;
use forl_types::{
    AxisStamp, CanonicalRecord, Digest32, QuadTemporalStamp, Refusal, SimTimeNs, TimeAxis,
    UtcInstant, WorldId,
};
use std::marker::PhantomData;
use std::num::{NonZeroU64, NonZeroU128};

/// Worked out field by field and in exact fractions by `make_records.py` beside it, not by forl-qty.
const RECORDS: &str = include_str!("../../../tests/fixtures/bd_043_3/records.tsv");

/// The rows of a kind in `records.tsv`, without the kind.
fn rows(kind: &str) -> Vec<Vec<&'static str>> {
    let split = |l: &'static str| l.split('\t').collect::<Vec<_>>();
    let of_kind = |l: Vec<&'static str>| (l[0] == kind).then(|| l[1..].to_vec());
    let found: Vec<_> = RECORDS.lines().map(split).filter_map(of_kind).collect();
    assert!(!found.is_empty(), "no {kind}");
    found
}

fn wanted(kind: &str, name: &str) -> Vec<&'static str> {
    let found: Vec<_> = rows(kind).into_iter().filter(|r| r[0] == name).collect();
    assert_eq!(found.len(), 1, "{kind} {name}");
    found[0][1..].to_vec()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The refusal of an error, printed for the end-to-end script.
fn refused<T: std::fmt::Debug>(case: &str, result: Result<T, QtyError>) -> (u16, u8) {
    let refusal = Refusal::try_from(&result.unwrap_err()).unwrap();
    let fix = format!("{:?}", refusal.fix());
    println!(
        "BD0433-REFUSAL {{\"case\":{case:?},\"code\":{},\"key\":{:?},\"subcase\":{:?},\"class\":\"{:?}\",\"exit\":{},\"owner\":{:?},\"raised_by\":{:?},\"fix\":{:?},\"what\":{:?}}}",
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

fn over(num: i128, den: u128) -> Rational {
    Rational::new(num, NonZeroU128::new(den).unwrap())
}

fn den(den: u64) -> NonZeroU64 {
    NonZeroU64::new(den).unwrap()
}

fn unit(id: &str) -> MeasureUnitId {
    MeasureUnitId::parse(id).unwrap()
}

fn usd() -> CurrencyId {
    CurrencyId::parse("USD").unwrap()
}

fn cad() -> CurrencyId {
    CurrencyId::parse("CAD").unwrap()
}

fn dollars(minor: Rational) -> ExactMoney {
    ExactMoney::new(minor, usd())
}

fn at_60f(net: bool) -> VolumeBasis {
    let std = StdTemp::Std60F;
    let stage = if net {
        VolumeStage::Nsv { std }
    } else {
        VolumeStage::Gsv { std }
    };
    VolumeBasis::new(stage, Ideality::Measured)
}

fn utc(t: i64) -> AxisStamp {
    let (valid, at) = ((UtcInstant(0), UtcInstant(1)), UtcInstant(t));
    AxisStamp::Utc(QuadTemporalStamp::new(TimeAxis::Utc, valid, None, at, at, None).unwrap())
}

fn sim(world: &str, t: i64) -> AxisStamp {
    let axis = TimeAxis::Sim(WorldId::parse(world).unwrap());
    let (valid, at) = ((SimTimeNs(0), SimTimeNs(1)), SimTimeNs(t));
    AxisStamp::Sim(QuadTemporalStamp::new(axis, valid, None, at, at, None).unwrap())
}

const fn rule(mode: RoundingMode, granularity_minor: u32) -> RoundingRule {
    RoundingRule {
        mode,
        granularity_minor,
        at: RoundingPoint::FaSlot,
    }
}

const HALF_EVEN: RoundingRule = rule(RoundingMode::HalfEven, 1);

/// SplitMix64: the same numbers on every host.
struct Numbers(u64);

impl Numbers {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

// Amounts and ledgers.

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
    // W-QTY-4: the wide column lasts for more than 10^22 days.
    assert!(i128::MAX / i128::from(DAILY_UMOL) > 10_i128.pow(22));
}

#[test]
fn step_delta_checked_widening_overflow_refuses_102() {
    for (column, name) in ELEMENT_COLUMNS.into_iter().enumerate() {
        for (edge, step) in [(i128::MAX, 1), (i128::MIN, -1)] {
            let (mut held, mut delta) = ([7; 8], [0; 8]);
            (held[column], delta[column]) = (edge, step);
            let ledger = ElementVec(held);
            let result = ledger.checked_apply_delta(StepDelta(delta));
            let error = result.clone().unwrap_err().to_string();
            // The refusal names the column and the last good value.
            assert!(error.contains(&format!("the {name} column holds {edge} ")));
            assert_eq!(refused("a full column", result), (102, 3));
            let whole = ElementVec(delta.map(i128::from));
            assert_eq!(refused("two ledgers", ledger.checked_add(whole)), (102, 3));
            // One step back from the edge there is room.
            (held[column], delta[column]) = (edge - i128::from(step), step);
            let ledger = ElementVec(held).checked_apply_delta(StepDelta(delta));
            assert_eq!(ledger.unwrap().0[column], edge);
        }
    }
    let widest = ElementVec::ZERO.checked_apply_delta(StepDelta([i64::MIN; 8]));
    assert_eq!(widest, Ok(ElementVec([i128::from(i64::MIN); 8])));
}

#[test]
fn a_hundred_thousand_steps_are_the_exact_sum_or_refused() {
    let mut numbers = Numbers(43);
    // Four columns next to each edge, so that many steps do not fit.
    let mut ledger = ElementVec([0, 1, 2, 3, 4, 5, 6, 7].map(|column: i128| {
        let inside = (column / 2) << 62;
        if column % 2 == 0 {
            i128::MAX - inside
        } else {
            i128::MIN + inside
        }
    }));
    let (mut taken, mut refusals) = (0, 0);
    for _ in 0..100_000 {
        let delta = StepDelta([0; 8].map(|_: i64| numbers.next() as i64));
        match ledger.checked_apply_delta(delta) {
            Ok(next) => (ledger, taken) = (next, taken + 1),
            Err(_) => refusals += 1,
        }
    }
    // Python's integers have no width. One step that wrapped, or one refused without need, and all of these differ.
    let mut found = vec![taken, refusals];
    found.extend(ledger.0);
    let row = &rows("steps")[0];
    assert_eq!(found.iter().map(i128::to_string).collect::<Vec<_>>(), *row);
    assert!(taken > 1_000 && refusals > 1_000, "{taken} and {refusals}");
    let held: Vec<u8> = ledger.0.iter().flat_map(|v| v.to_le_bytes()).collect();
    println!("BD0433-DIGEST ledger {}", Digest32::of_content(&held));
}

#[test]
fn ringal_amount_exact_i128() {
    // Far above 2^53, where a float loses the single gallon.
    let many = Amount::<RinGal>::new(9_007_199_254_740_993);
    let sum = many.checked_add(Amount::new(1)).unwrap();
    assert_eq!(sum.value() - many.value(), 1);
    let full = Amount::<RinGal>::new(i128::MAX);
    assert_eq!(
        refused("an amount", full.checked_add(Amount::new(1))),
        (102, 3)
    );
    let least = Amount::<RinGal>::new(i128::MIN);
    assert_eq!(
        refused("an amount", least.checked_sub(Amount::new(1))),
        (102, 3)
    );
    assert_eq!(refused("an amount", full.checked_mul(2)), (102, 3));
    assert_eq!(unit(RinGal::UNIT_NAME).row().counted_by, Some("RinGal"));
}

#[test]
fn micro_bbl_add_requires_equal_basis_refuses_105() {
    let sum = |a: &VolumeBasis, b: &VolumeBasis| {
        BasisVolumeAmount::new(1_000, a.clone()).checked_add(&BasisVolumeAmount::new(1, b.clone()))
    };
    let warm = ObservedTemp::from_fahrenheit(90.0).unwrap();
    let std = StdTemp::Std15C;
    let ideal = VolumeStage::Nsv {
        std: StdTemp::Std60F,
    };
    let bases = [
        at_60f(true),
        at_60f(false),
        VolumeBasis::new(VolumeStage::Nsv { std }, Ideality::Measured),
        VolumeBasis::new(VolumeStage::Gov { t_obs: warm }, Ideality::Measured),
        VolumeBasis::new(VolumeStage::Tov { t_obs: warm }, Ideality::Measured),
        VolumeBasis::new(ideal, Ideality::IdealVol60),
    ];
    for (i, a) in bases.iter().enumerate() {
        for (j, b) in bases.iter().enumerate() {
            if i == j {
                assert_eq!(sum(a, b), Ok(BasisVolumeAmount::new(1_001, a.clone())));
            } else {
                assert_eq!(refused("two volumes", sum(a, b)), (105, 3), "{i} {j}");
            }
        }
    }
}

#[test]
fn same_basis_amounts_add_exactly() {
    let mut numbers = Numbers(7);
    let (mut sum, mut plain) = (BasisVolumeAmount::new(0, at_60f(true)), 0_i128);
    for _ in 0..10_000 {
        // Ten thousand parts below 2^112 stay below 2^127.
        let part = i128::from(numbers.next() as i64) * i128::from(numbers.next() >> 15);
        sum = sum
            .checked_add(&BasisVolumeAmount::new(part, at_60f(true)))
            .unwrap();
        plain += part;
        assert_eq!(sum.amount.value(), plain);
    }
}

// Money.

#[test]
fn w_qty_5_rounding_order_0_vs_1_cent() {
    let half = dollars(over(1, 2));
    // Two effects of half a cent, each rounded: nothing, and twice half a cent is left out.
    let (first, event) = round_money(HALF_EVEN, &half).unwrap();
    let (second, _) = round_money(HALF_EVEN, &half).unwrap();
    assert_eq!(first.checked_add(&second), Ok(Money::new(0, usd())));
    let left_out = event.residual().checked_add(event.residual());
    assert_eq!(left_out, Ok(Rational::from_int(1)));
    // Added up first: one cent, and nothing is left out.
    let (sum, event) = round_money(HALF_EVEN, &half.checked_add(&half).unwrap()).unwrap();
    assert_eq!(sum, Money::new(1, usd()));
    assert_eq!(event.residual(), Rational::from_int(0));
    let apart = first.minor + second.minor;
    println!(
        "BD0433-ROUNDING {{\"apart\":{apart},\"together\":{}}}",
        sum.minor
    );
}

#[test]
fn every_mode_rounds_as_pythons_decimal_does() {
    let modes = [
        RoundingMode::HalfEven,
        RoundingMode::HalfUp,
        RoundingMode::Down,
        RoundingMode::Up,
    ];
    let table = rows("round");
    for row in &table {
        let mode = modes.into_iter().find(|m| m.name() == row[0]).unwrap();
        let exact = over(row[2].parse().unwrap(), row[3].parse().unwrap());
        let rule = rule(mode, row[1].parse().unwrap());
        let (money, event) = round_money(rule, &dollars(exact)).unwrap();
        assert_eq!(money.minor.to_string(), row[4], "{row:?}");
        // What the books owe one another is rounded alike on both sides.
        let owed = Rational::from_int(0).checked_sub(exact).unwrap();
        let (owed, _) = round_money(rule, &dollars(owed)).unwrap();
        assert_eq!(owed.minor, -money.minor, "{row:?}");
        // The record keeps the rule, the exact value, and what is left out of it.
        assert_eq!((event.rule(), event.exact()), (rule, exact));
        assert_eq!(event.rounded(), &money);
        let whole = Rational::from_int(money.minor).checked_add(event.residual());
        assert_eq!(whole, Ok(exact), "{row:?}");
    }
    assert!(modes.iter().all(|m| table.iter().any(|r| r[0] == m.name())));
}

#[test]
fn rounding_only_at_declared_point_writes_event_with_residual() {
    // A thousand lines, of a third of a cent and of seven cents: what each leaves out adds up to what is missing.
    let zero = Rational::from_int(0);
    let (mut exact, mut rounded, mut left_out) = (zero, 0, zero);
    for line in 0..1_000 {
        let part = over(1 + 20 * (line % 2), 3);
        let (money, event) = round_money(rule(RoundingMode::HalfUp, 1), &dollars(part)).unwrap();
        exact = exact.checked_add(part).unwrap();
        rounded += money.minor;
        left_out = left_out.checked_add(event.residual()).unwrap();
        assert_eq!(event.rule().at, RoundingPoint::FaSlot);
    }
    assert_eq!((rounded, left_out), (3_500, over(500, 3)));
    assert_eq!(Rational::from_int(rounded).checked_add(left_out), Ok(exact));
    // No multiple of nothing, and no money that does not fit.
    let none = round_money(rule(RoundingMode::Down, 0), &dollars(exact));
    assert!(matches!(none, Err(QtyError::InvalidDomain { .. })));
    let most = dollars(Rational::from_int(i128::MAX));
    assert_eq!(
        refused("a rounding", round_money(rule(RoundingMode::Up, 5), &most)),
        (102, 3)
    );
    // Next to the limits both signs are rounded alike, and what is left out is exact.
    for (num, minor, left) in [(i128::MAX, 1 << 126, -1), (-i128::MAX, -(1 << 126), 1)] {
        let half = dollars(over(num, 2));
        let (money, event) = round_money(rule(RoundingMode::HalfUp, 1), &half).unwrap();
        assert_eq!((money.minor, event.residual()), (minor, over(left, 2)));
    }
    let speck = dollars(over(1, u128::MAX));
    let (money, event) = round_money(HALF_EVEN, &speck).unwrap();
    assert_eq!((money.minor, event.residual()), (0, speck.minor));
    // The least number is a multiple of one, and stays.
    let least = dollars(Rational::from_int(i128::MIN));
    let (money, event) = round_money(HALF_EVEN, &least).unwrap();
    assert_eq!((money.minor, event.residual()), (i128::MIN, zero));
}

#[test]
fn money_minor_units_rational_price_exact() {
    let (net, micro) = (at_60f(true), Amount::<MicroBblUnit>::new(1_234_567_891));
    let price = |num, over, per: &str, basis: Option<&VolumeBasis>| {
        UnitPrice::new(num, den(over), usd(), unit(per), basis.cloned()).unwrap()
    };
    let crude = price(7_525, 1, "bbl", Some(&net));
    let gasoline = price(21_455, 100, "gal", Some(&net));
    let coke = price(61_250, 1, "t", None);
    let rins = price(1_331, 10, "rin_gal", None);
    let costs = [
        ("crude", crude.cost(micro, Some(&net))),
        // By the gallon, of what is counted in barrels.
        ("gasoline", gasoline.cost(micro, Some(&net))),
        (
            "coke",
            coke.cost(Amount::<MilliKgVac>::new(987_654_321), None),
        ),
        ("rins", rins.cost(Amount::<RinGal>::new(7_777_777), None)),
    ];
    for (name, cost) in costs {
        let row = wanted("cost", name);
        let exact = over(row[0].parse().unwrap(), row[1].parse().unwrap());
        assert_eq!(cost, Ok(dollars(exact)), "{name}");
    }
    // A barrel is 42 gallons, and not nearly.
    let barrel = gasoline.cost(Amount::<MicroBblUnit>::new(1_000_000), Some(&net));
    assert_eq!(barrel, Ok(dollars(over(21_455 * 42, 100))));

    // The price of a net barrel buys no gross one, and a price by volume says which barrel it means.
    let gross = crude.cost(micro, Some(&at_60f(false)));
    assert_eq!(refused("a net price", gross), (105, 3));
    assert_eq!(refused("no basis", crude.cost(micro, None)), (105, 3));
    let rin = Amount::<RinGal>::new(1);
    assert_eq!(refused("a basis", rins.cost(rin, Some(&net))), (105, 3));
    let vague = UnitPrice::new(7_525, den(1), usd(), unit("bbl"), None);
    assert_eq!(refused("a vague price", vague), (105, 3));
    let odd = UnitPrice::new(61_250, den(1), usd(), unit("t"), Some(net.clone()));
    assert_eq!(refused("an odd price", odd), (105, 3));
    let daily = UnitPrice::new(150, den(1), usd(), unit("bbl/d"), None);
    assert_eq!(refused("a price by the day", daily), (105, 3));
    // Tonnes have no price by the RIN.
    let wrong = rins.cost(Amount::<MilliKgVac>::new(1), None);
    assert!(matches!(wrong, Err(QtyError::WrongDimension { .. })));

    // Two spellings of a price are one, and oil can cost less than nothing.
    assert_eq!(price(15_050, 2, "bbl", Some(&net)), crude);
    assert_eq!((crude.num(), crude.den()), (7_525, den(1)));
    let below = price(-3_763, 1, "bbl", Some(&net));
    let sold = below.cost(Amount::<MicroBblUnit>::new(2_000_000), Some(&net));
    assert_eq!(sold, Ok(dollars(Rational::from_int(-7_526))));

    // Currencies do not add up, in no form of money.
    let cent = Money::new(1, cad());
    let foreign = [
        Money::new(1, usd()).checked_add(&cent).map(|_| ()),
        Money::new(1, usd()).checked_sub(&cent).map(|_| ()),
        dollars(over(1, 3))
            .checked_add(&ExactMoney::from(&cent))
            .map(|_| ()),
    ];
    for sum in foreign {
        assert!(matches!(sum, Err(QtyError::CurrencyMismatch { .. })));
    }
    // A type can name the currency too.
    let cents = Amount::<MinorUnit<Cad>>::new(2).checked_add(Amount::new(3));
    assert_eq!(Money::from(cents.unwrap()), Money::new(5, cad()));
    let full = Money::new(i128::MAX, usd()).checked_add(&Money::new(1, usd()));
    assert_eq!(refused("money", full), (102, 3));
    let least = Money::new(i128::MIN, usd()).checked_sub(&Money::new(1, usd()));
    assert_eq!(refused("money", least), (102, 3));
}

#[test]
fn fractions_overflow_late_and_never_wrap() {
    // The least numerator keeps its sign and its size.
    let least = over(i128::MIN, 1 << 127);
    assert_eq!((least.num(), least.den().get()), (-1, 1));
    assert_eq!(over(i128::MIN, 1), Rational::from_int(i128::MIN));
    // Equal denominators are not multiplied, and what cancels does not overflow.
    let tiny = over(1, 10_u128.pow(38));
    assert_eq!(tiny.checked_add(tiny), Ok(over(2, 10_u128.pow(38))));
    let large = Rational::from_int(10_i128.pow(38));
    assert_eq!(tiny.checked_mul(large), Ok(Rational::from_int(1)));
    let full = Rational::from_int(i128::MAX);
    let two = Rational::from_int(2);
    for result in [
        full.checked_add(two),
        full.checked_mul(two),
        two.checked_sub(Rational::from_int(i128::MIN)),
        // 4e38 is above u128::MAX, and 3e38 is not.
        tiny.checked_mul(over(1, 4)),
        over(1, u128::MAX).checked_add(over(1, 2)),
    ] {
        assert_eq!(refused("a fraction", result), (102, 3));
    }
}

#[test]
fn fx_rate_axis_mismatch_refuses_109() {
    let rate = |stamp| FxRate::new(135, den(100), usd(), cad(), stamp).unwrap();
    let hundred = dollars(Rational::from_int(100));
    // A public rate on UTC and a game's in its own time, each for its own money.
    for (stamp, at) in [
        (utc(1_000), utc(5)),
        (sim("world-a", 1_000), sim("world-a", 5)),
    ] {
        let there = rate(stamp).convert(&hundred, &at);
        assert_eq!(there, Ok(ExactMoney::new(Rational::from_int(135), cad())));
    }
    for (case, stamp, at) in [
        ("a public rate in a game", utc(1), sim("world-a", 1)),
        ("a game's rate outside", sim("world-a", 1), utc(1)),
        ("another game's rate", sim("world-b", 1), sim("world-a", 1)),
    ] {
        assert_eq!(refused(case, rate(stamp).convert(&hundred, &at)), (109, 3));
    }
    let back = rate(utc(1)).convert(&ExactMoney::new(over(1, 3), cad()), &utc(1));
    assert!(matches!(back, Err(QtyError::CurrencyMismatch { .. })));
    for (num, to) in [(0, cad()), (-135, cad()), (1, usd())] {
        assert!(FxRate::new(num, den(1), usd(), to, utc(1)).is_err());
    }
}

// Hazards.

#[test]
fn failure_frequency_is_not_probability() {
    // An inherent constant that holds where the bound does hides the trait's, which holds for every type.
    trait Without {
        const HAS: bool = false;
    }
    struct Into2<A, B>(PhantomData<(A, B)>);
    struct Compares<A, B>(PhantomData<(A, B)>);
    impl<A, B> Without for Into2<A, B> {}
    impl<A, B> Without for Compares<A, B> {}
    impl<A: Into<B>, B> Into2<A, B> {
        const HAS: bool = true;
    }
    impl<A: PartialEq<B>, B> Compares<A, B> {
        const HAS: bool = true;
    }
    type F = FailureFrequency;
    type P = Probability;
    let found = [
        (
            "a control: a small number into a large one",
            Into2::<u8, u16>::HAS,
            true,
        ),
        ("a control: a rate with a rate", Compares::<F, F>::HAS, true),
        ("a rate into a probability", Into2::<F, P>::HAS, false),
        ("a probability into a rate", Into2::<P, F>::HAS, false),
        (
            "the number 2 into a probability",
            Into2::<f64, P>::HAS,
            false,
        ),
        ("the number 2 into a rate", Into2::<f64, F>::HAS, false),
        ("a rate into a number", Into2::<F, f64>::HAS, false),
        ("a probability into a number", Into2::<P, f64>::HAS, false),
        ("a rate with a probability", Compares::<F, P>::HAS, false),
        ("a probability with a rate", Compares::<P, F>::HAS, false),
        (
            "a probability with a number",
            Compares::<P, f64>::HAS,
            false,
        ),
    ];
    for (name, has, wanted) in found {
        assert_eq!(has, wanted, "{name}");
    }
}

fn hazard(value: f64) -> Result<IntegratedHazard, QtyError> {
    IntegratedHazard::new(value, (SimTimeNs(0), SimTimeNs(1)), "running at the start")
}

#[test]
fn integrated_hazard_fx_edr_10_known_answer() {
    let of = |value| Probability::from_integrated_hazard(&hazard(value).unwrap()).value();
    // FX-EDR-10: a constant hazard of 2 a year over one year and over two.
    let rate = FailureFrequency::per_year(2.0).unwrap().value_per_year();
    assert!((of(rate) - 0.864_664_7).abs() < 5e-8);
    assert!((of(2.0 * rate) - 0.981_684_4).abs() < 5e-8);
    let mut digits = String::new();
    for row in rows("hazard") {
        let exact: f64 = row[1].parse().unwrap();
        let got = of(row[0].parse().unwrap());
        // The last few bits at every size, where 1 - exp(-H) would have lost half of the digits of a small one.
        assert!((got - exact).abs() <= 4.0 * f64::EPSILON * exact, "{row:?}");
        assert!((0.0..=1.0).contains(&got) && got.is_sign_positive());
        digits += &format!("{:016x}", got.to_bits());
    }
    println!(
        "BD0433-DIGEST hazards {}",
        Digest32::of_content(digits.as_bytes())
    );
}

#[test]
fn a_hazard_states_its_horizon_and_what_is_at_risk() {
    let (start, end) = (SimTimeNs(10), SimTimeNs(20));
    let stated = IntegratedHazard::new(0.5, (start, end), "tube 7, unplugged").unwrap();
    assert_eq!((stated.value(), stated.horizon()), (0.5, (start, end)));
    assert_eq!(stated.at_risk_condition(), "tube 7, unplugged");
    for horizon in [(end, start), (start, start)] {
        assert!(IntegratedHazard::new(0.5, horizon, "running").is_err());
    }
    assert!(IntegratedHazard::new(0.5, (start, end), " ").is_err());
    for wrong in [-1e-9, f64::NAN, f64::INFINITY] {
        assert!(hazard(wrong).is_err(), "{wrong}");
        assert!(FailureFrequency::per_year(wrong).is_err(), "{wrong}");
    }
}

// Records.

/// The record is the one in `records.tsv`, reads back, and no shortened, lengthened or renamed one does.
fn golden<T>(name: &str, value: &T) -> String
where
    T: CanonicalRecord<Error = QtyError> + PartialEq + std::fmt::Debug,
{
    let bytes = value.encode();
    assert_eq!([hex(&bytes).as_str()], wanted("record", name)[..], "{name}");
    assert_eq!(T::decode(&bytes).as_ref(), Ok(value), "{name}");
    for end in 0..bytes.len() {
        assert!(T::decode(&bytes[..end]).is_err(), "{name} up to {end}");
    }
    let longer = [&bytes[..], &[0]].concat();
    let mut newer = bytes.clone();
    // The last character of the schema's name is its version.
    newer[T::SCHEMA.len()] = b'2';
    for (case, wrong) in [("a longer record", longer), ("a newer record", newer)] {
        assert_eq!(refused(case, T::decode(&wrong)).0, 902, "{name}");
    }
    hex(&bytes)
}

#[test]
fn records_have_one_encoding() {
    let net = at_60f(true);
    let price = |per, num, over, basis| UnitPrice::new(num, den(over), usd(), unit(per), basis);
    let half = round_money(HALF_EVEN, &dollars(over(1, 2))).unwrap().1;
    let all = [
        golden("rins", &Amount::<RinGal>::new(-50_000)),
        golden(
            "barrels",
            &BasisVolumeAmount::new(98_008_090_000, net.clone()),
        ),
        golden("money", &Money::new(-752_500, usd())),
        golden("price-bbl", &price("bbl", 7_525, 1, Some(net)).unwrap()),
        golden("price-rin", &price("rin_gal", 1_331, 10, None).unwrap()),
        golden(
            "fx",
            &FxRate::new(135, den(100), usd(), cad(), utc(1_000)).unwrap(),
        ),
        golden("event", &half),
    ];
    println!(
        "BD0433-DIGEST records {}",
        Digest32::of_content(all.concat().as_bytes())
    );
}

/// The record with the first `from` in it as `to`.
fn changed(bytes: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
    let at = bytes.windows(from.len()).position(|w| w == from).unwrap();
    [&bytes[..at], to, &bytes[at + from.len()..]].concat()
}

#[test]
fn a_record_that_says_what_cannot_be_is_refused() {
    let net = Some(at_60f(true));
    let price = UnitPrice::new(7_525, den(1), usd(), unit("bbl"), net.clone()).unwrap();
    let fx = FxRate::new(135, den(100), usd(), cad(), utc(1_000)).unwrap();
    let half = round_money(HALF_EVEN, &dollars(over(1, 2))).unwrap().1;
    let (price, fx, half) = (price.encode(), fx.encode(), half.encode());
    let (wide, narrow) = (|n: i128| n.to_le_bytes(), |n: u64| n.to_le_bytes());

    // 15050/2 for 7525/1: another spelling of the same price.
    let twice = changed(&price, &wide(7_525), &wide(15_050));
    let twice = changed(&twice, &narrow(1), &narrow(2));
    let free = changed(&price, &narrow(1), &narrow(0));
    let furlong = changed(&price, b"\x03bbl", b"\x03bbq");
    let small = changed(&price, b"USD", b"usd");
    for wrong in [twice, free, furlong, small] {
        assert_eq!(refused("a price", UnitPrice::decode(&wrong)), (902, 5));
    }
    let nothing = changed(&fx, &wide(27), &wide(0));
    let same = changed(&fx, b"CAD", b"USD");
    let sample = changed(&fx, &[1, 1, 1, 1], &[1, 1, 1, 7]);
    let twice = changed(&fx, &wide(27), &wide(54));
    let twice = changed(&twice, &narrow(20), &narrow(40));
    for wrong in [nothing, same, sample, twice] {
        assert_eq!(refused("a rate", FxRate::decode(&wrong)), (902, 5));
    }
    // Half a cent is not a cent when it is rounded to even, and nothing else was left out.
    let number = |n| [&[16][..], &wide(n)].concat();
    let cent = changed(&half, &number(0), &number(1));
    let up = changed(&half, b"\x09half_even", b"\x07half_up");
    let nowhere = changed(&half, b"fa_slot", b"fa_slab");
    for wrong in [cent, up, nowhere] {
        let read = RoundingEvent::<Money>::decode(&wrong);
        assert_eq!(refused("a rounding", read), (902, 5));
    }
    // Moles are no gallons.
    let moles = Amount::<MicroMol>::new(5).encode();
    let read = Amount::<RinGal>::decode(&moles);
    assert_eq!(refused("an amount", read), (902, 5));
}
