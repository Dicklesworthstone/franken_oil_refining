//! BD-139, first slice: dated rules, the cheapest way to meet the renewable fuel obligation, and the limits that no price can buy.

use forl_rulebook::day;
use forl_rulebook::gazette::{NoRule, Proposition};
use forl_rulebook::rfs::{
    Breach, Cheapest, Code, Law, PARTS, Parts, Prices, Retired, RfsAccount, RinLotId, Standards,
    Use, cheapest, law, obligation, pack,
};
use forl_types::UtcInstant;

/// The plan's made-up card of section 30.4: $3.00, $2.00, $1.95 and $1.20.
const TOY: Prices = Prices {
    d3: 30_000,
    d4: 20_000,
    d5: 19_500,
    d6: 12_000,
    d7: None,
    waiver: None,
};

#[test]
fn a_day_is_counted_as_the_calendar_counts_it() {
    const DAY: i64 = 86_400_000_000_000;
    assert_eq!(day(1970, 1, 1).0, 0);
    assert_eq!(day(1969, 12, 31).0, -DAY);
    assert_eq!(day(2000, 3, 1).0 - day(2000, 2, 28).0, 2 * DAY);
    assert_eq!(day(2100, 3, 1).0 - day(2100, 2, 28).0, DAY);
    // 2026-06-15 is day 20,619 after 1970-01-01: 56 years of 365 days, 14 leap days, and 165 days.
    assert_eq!(
        day(2026, 6, 15).0,
        (56 * 365 + 14 + 31 + 28 + 31 + 30 + 31 + 14) * DAY
    );
}

#[test]
#[should_panic(expected = "a day of that month")]
fn no_calendar_has_a_31_february() {
    day(2026, 2, 31);
}

#[test]
#[should_panic(expected = "a month from 1 to 12")]
fn no_year_has_a_thirteenth_month() {
    day(2026, 13, 1);
}

#[test]
#[should_panic(expected = "a year that can be counted")]
fn nanoseconds_do_not_reach_the_year_2262() {
    day(2262, 1, 1);
}

/// Table 1 to paragraph (a) of 40 CFR 80.1405, typed in from the two rules in the Federal Register once more.
const PRINTED: &str = "
    2023-07-12 2025 0.81 3.15 4.31 13.13
    2026-04-01 2025 0.71 3.15 4.31 13.13
    2026-04-01 2026 0.79 5.24 6.42 15.50
    2026-04-01 2027 0.84 5.37 6.61 15.78";

/// The first moment at which everybody can know what was printed on a day.
fn after(print: UtcInstant) -> UtcInstant {
    UtcInstant(print.0 + day(1970, 1, 2).0)
}

#[test]
fn the_percentages_are_the_ones_in_print() {
    let pack = pack().unwrap();
    let mut rows = 0;
    for line in PRINTED.trim().lines() {
        let mut words = line.split_whitespace();
        let mut date = words.next().unwrap().split('-');
        let [y, m, d] = std::array::from_fn(|_| date.next().unwrap().parse().unwrap());
        let year = words.next().unwrap().parse().unwrap();
        let found = law(&pack, year, after(day(y, m, d))).unwrap();
        let numbers = words.map(|word| word.replace('.', "").parse::<u16>().unwrap());
        assert_eq!(found.standards[..], numbers.collect::<Vec<_>>(), "{line}");
        rows += 1;
    }
    // Four numbers in each of these lines, but the rule of 2026 printed three of 2025 as they were.
    assert_eq!(pack.editions().len(), rows * 4 - 3);
    let all = pack.editions().iter();
    assert!(all.clone().all(|one| one.starts() < one.until.unwrap()));
    assert_eq!(all.filter(|one| !one.supersedes.is_empty()).count(), 1);
}

#[test]
fn nobody_reads_a_rule_before_it_is_published() {
    let pack = pack().unwrap();
    let missing = || NoRule::Missing(Proposition::new("RFS", "US", "cellulosic"));
    // Nobody can say when on its day the rule was printed. Before that day was over nobody goes by it, and afterwards everybody can.
    let known = after(day(2026, 4, 1));
    let before = UtcInstant(known.0 - 1);
    assert_eq!(law(&pack, 2026, before), Err(missing()));
    let found = law(&pack, 2026, known).unwrap();
    assert_eq!(found.standards, [79, 524, 642, 1550]);
    assert_eq!(found.sources.len(), 1);
    assert!(found.sources[0].starts_with("91 FR 16388"));
    // The first number of 2025 was lowered after the year was over and before it had to be settled. So it matters who asks when, and not when the gallons were made.
    let then = law(&pack, 2025, before).unwrap();
    let now = law(&pack, 2025, known).unwrap();
    assert_eq!(then.standards, [81, 315, 431, 1313]);
    assert_eq!(now.standards, [71, 315, 431, 1313]);
    assert_eq!((then.sources.len(), now.sources.len()), (1, 2));
    assert!(now.sources[0].starts_with("91 FR 16388"));
    // What the pack does not have is no zero, in its calendar or out of it.
    for year in [0, 2019, 2024, 2028, u16::MAX] {
        assert_eq!(law(&pack, year, known), Err(missing()), "{year}");
    }
}

/// What it would cost if each of the four categories were paid for on its own.
fn four_times(owed: Standards, prices: Prices) -> i64 {
    let price = [prices.d3, prices.d4, prices.d5, prices.d6].map(i64::from);
    owed.into_iter()
        .zip(price)
        .map(|(rins, price)| i64::from(rins) * price)
        .sum()
}

#[test]
fn the_plans_two_worked_examples_come_out() {
    let owed = [60, 450, 600, 1400];
    let toy = cheapest(owed, TOY).unwrap();
    assert_eq!(toy.micro_usd_a_barrel(), 9_305_100);
    assert!(toy.proved(owed, TOY));
    // Paying for each category on its own comes to $16.51, which is 1.77 times as much.
    assert_eq!(four_times(owed, TOY) * 42 / 100, 16_506_000);

    let owed = law(&pack().unwrap(), 2026, day(2026, 12, 31))
        .unwrap()
        .standards;
    let card = Prices {
        d4: 19_500,
        d6: 17_900,
        ..TOY
    };
    let year = cheapest(owed, card).unwrap();
    assert_eq!(year.micro_usd_a_barrel(), 12_432_714);
    assert_eq!(
        year.buys,
        [(Use::D3, 79), (Use::D4, 524), (Use::D4, 39), (Use::D6, 908)]
    );
    assert!(year.proved(owed, card));
    // 0.296017 dollars a gallon. A begun cent counts.
    assert_eq!(year.cents(1_000_000), 29_601_700);
    assert_eq!(year.cents(1), 30);
    assert_eq!(year.cents(0), 0);
}

/// Numbers that a seed gives, the same every time.
struct Dice(u64);

impl Dice {
    fn below(&mut self, sides: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (mixed ^ (mixed >> 31)) % sides
    }

    fn prices(&mut self, sides: u64) -> Prices {
        let mut price = || self.below(sides) as i32;
        let [d3, d4, d5, d6, d7, waiver] = std::array::from_fn(|_| price());
        let d7 = (self.below(2) == 0).then_some(d7);
        let waiver = (self.below(2) == 0).then_some(waiver);
        Prices {
            d3,
            d4,
            d5,
            d6,
            d7,
            waiver,
        }
    }
}

/// The determinant of four columns, by the first row of what is left of them.
fn determinant(columns: &[Vec<i128>]) -> i128 {
    let [first, rest @ ..] = columns else {
        return 1;
    };
    let minor = |row: usize| {
        let keep = |column: &Vec<i128>| {
            let mut left = column.clone();
            left.remove(row);
            left
        };
        determinant(&rest.iter().map(keep).collect::<Vec<_>>())
    };
    let signed = |row: usize| {
        if row.is_multiple_of(2) {
            first[row]
        } else {
            -first[row]
        }
    };
    let rows = (0..first.len()).filter(|row| first[*row] != 0);
    rows.map(|row| signed(row) * minor(row)).sum()
}

/// The least cost at any corner of the linear program: four of its columns, among them what is bought beyond each category's need, and the one solution that they have. If there
/// is a cheapest purchase, one of the corners is one.
fn least_at_a_corner(owed: Standards, prices: Prices) -> i128 {
    let mut columns: Vec<(Vec<i128>, i128)> = Vec::new();
    for code in Use::ALL {
        if let Some(price) = prices.of(code) {
            columns.push((code.serves().map(i128::from).to_vec(), price.into()));
        }
    }
    for category in 0..4 {
        let beyond = (0..4).map(|row| -i128::from(row == category));
        columns.push((beyond.collect(), 0));
    }
    let owed: Vec<i128> = owed.into_iter().map(i128::from).collect();
    let mut least = i128::MAX;
    for chosen in 0_u32..1 << columns.len() {
        if chosen.count_ones() != 4 {
            continue;
        }
        let some = (0..columns.len()).filter(|place| chosen >> place & 1 == 1);
        let some: Vec<_> = some.map(|place| &columns[place]).collect();
        let matrix: Vec<Vec<i128>> = some.iter().map(|one| one.0.clone()).collect();
        let size = determinant(&matrix);
        // This is why no fraction is ever needed.
        assert!((-1..=1).contains(&size), "{matrix:?}");
        if size == 0 {
            continue;
        }
        let bought = (0..4).map(|place| {
            let mut other = matrix.clone();
            other[place].clone_from(&owed);
            determinant(&other) * size
        });
        let bought: Vec<i128> = bought.collect();
        if bought.iter().all(|rins| *rins >= 0) {
            let cost = bought.iter().zip(&some).map(|(rins, one)| rins * one.1);
            least = least.min(cost.sum());
        }
    }
    least
}

#[test]
fn nothing_cheaper_is_found_by_trying_everything() {
    let mut dice = Dice(139);
    let (mut sevens, mut credits) = (0, 0);
    for round in 0..1_000 {
        // Any four numbers, also ones that no law would write, such as a total below the advanced one. Small ones first, where many purchases cost the same.
        let (rins, cents) = if round < 500 {
            (4, 6)
        } else {
            (1 << 16, 1 << 31)
        };
        let owed: Standards = std::array::from_fn(|_| dice.below(rins) as u16);
        let prices = dice.prices(cents);
        let found = cheapest(owed, prices).unwrap();
        let least = least_at_a_corner(owed, prices);
        assert_eq!(i128::from(found.cost), least, "{owed:?} {prices:?}");
        assert!(found.proved(owed, prices), "{owed:?} {prices:?} {found:?}");
        let has = |wanted: fn(&Use) -> bool| found.buys.iter().any(|buy| wanted(&buy.0));
        sevens += usize::from(has(|code| {
            (Use::D7AsCellulosic..=Use::D7AsAdvanced).contains(code)
        }));
        credits += usize::from(has(|code| *code == Use::WaiverCredit));
    }
    assert!(
        sevens > 100 && credits > 50,
        "{sevens} with D7, {credits} with credits"
    );
}

#[test]
fn the_proof_holds_for_large_numbers() {
    let mut dice = Dice(1_427);
    for _ in 0..20_000 {
        let owed: Standards = std::array::from_fn(|_| dice.below(1 << 16) as u16);
        let prices = dice.prices(1 << 31);
        let found = cheapest(owed, prices).unwrap();
        assert!(found.proved(owed, prices), "{owed:?} {prices:?} {found:?}");
    }
}

#[test]
fn each_part_of_the_proof_is_needed() {
    // Ten advanced RINs are owed, five in all, and the cheapest are ten D5 for 30.
    let owed = [0, 0, 10, 5];
    let prices = Prices {
        d3: 4,
        d4: 4,
        d5: 3,
        d6: 1,
        d7: None,
        waiver: None,
    };
    let of = |code, rins, cost, worth| Cheapest {
        buys: vec![(code, rins)],
        cost,
        worth,
    };
    let right = of(Use::D5, 10, 30, [1, 1, 3, 0]);
    assert_eq!(cheapest(owed, prices), Ok(right.clone()));
    assert!(right.proved(owed, prices));
    // Every one of these breaks one part only: too few RINs, a cost that nobody paid, a RIN that is worth more than its price, a worth below nothing, and a
    // worth that does not come to the cost. All but the first two serve the law with D3 for 40.
    let wrong = [
        of(Use::D5, 5, 15, [0, 0, 1, 1]),
        of(Use::D5, 10, 25, [0, 0, 2, 1]),
        of(Use::D3, 10, 40, [0, 0, 4, 0]),
        of(Use::D3, 10, 40, [0, 0, 5, -2]),
        of(Use::D3, 10, 40, [0; 4]),
    ];
    for one in wrong {
        assert!(!one.proved(owed, prices), "{one:?}");
    }
    // A cheaper D7 makes the same purchase no longer the cheapest, although it still serves all four.
    let owed = [60, 450, 600, 1400];
    let without = cheapest(owed, TOY).unwrap();
    let with = Prices {
        d7: Some(19_999),
        ..TOY
    };
    assert!(!without.proved(owed, with));
    assert!(cheapest(owed, with).unwrap().cost < without.cost);
}

#[test]
fn a_price_below_nothing_is_refused_and_nothing_itself_is_a_price() {
    let below = Prices { d6: -100, ..TOY };
    let why = cheapest([60, 450, 600, 1400], below).unwrap_err();
    assert_eq!((why.code, why.said.as_str()), (Use::D6, "-0.01"));
    let free = Prices::usd(["0"; 4], None, None).unwrap();
    assert_eq!(cheapest([60, 450, 600, 1400], free).unwrap().cost, 0);
}

const NOTHING: Parts = [0; 4];
/// A million gallons in 2026 owe 7,900 cellulosic RINs, 52,400 of diesel, 64,200 advanced and 155,000 in all.
const GALLONS: u64 = 1_000_000;
const OWED: Standards = [79, 524, 642, 1550];

fn lot(code: Code, year: u16, rins: u64) -> (RinLotId, u64) {
    let number = 1;
    (RinLotId { year, code, number }, rins)
}

/// All of a lot, counted toward everything that its code serves.
fn all((lot, rins): (RinLotId, u64)) -> Retired {
    let toward = match lot.code {
        Code::D7 => Use::D7AsCellulosic.serves(),
        code => code.serves(),
    };
    Retired { lot, rins, toward }
}

/// The account after a year with these lots, or why it cannot be closed.
fn settle(
    year: u16,
    standards: Standards,
    gallons: u64,
    carried: Parts,
    lots: &[(RinLotId, u64)],
    retired: &[Retired],
) -> Result<RfsAccount, Breach> {
    let mut account = RfsAccount::starting(year, carried);
    for (lot, rins) in lots {
        account.buy(*lot, *rins).unwrap();
    }
    let law = Law {
        year,
        standards,
        sources: Vec::new(),
    };
    account.open(&law, gallons).unwrap();
    account.retire(retired).map_err(|why| why.breach)?;
    let short = account.close().map_err(|why| why.breach)?;
    assert_eq!((account.carried(), account.year()), (short, year + 1));
    Ok(account)
}

/// What is short after a year of `GALLONS`, or why it cannot be closed.
fn short(
    year: u16,
    carried: Parts,
    lots: &[(RinLotId, u64)],
    retired: &[Retired],
) -> Result<Parts, Breach> {
    settle(year, OWED, GALLONS, carried, lots, retired).map(|account| account.carried())
}

#[test]
fn a_fifth_may_be_a_year_old_and_not_one_more() {
    let owed = obligation(OWED, GALLONS, NOTHING);
    assert_eq!(owed, [7_900, 52_400, 64_200, 155_000].map(|k| k * PARTS));
    // In each category: as many old RINs as the law lets through, the rest new, and then one more old for one new.
    let codes = [Code::D3, Code::D4, Code::D5, Code::D6];
    for (category, (code, parts)) in codes.into_iter().zip(owed).enumerate() {
        let rins = (parts / PARTS) as u64;
        let mut toward = [false; 4];
        toward[category] = true;
        let year = |old: u64| {
            let lots = [lot(code, 2026, rins - old), lot(code, 2025, old)];
            let retired = lots.map(|one| Retired { toward, ..all(one) });
            short(2026, NOTHING, &lots, &retired).map(|short| short[category])
        };
        assert_eq!(year(0), Ok(0));
        assert_eq!(year(rins / 5), Ok(0));
        assert_eq!(year(rins / 5 + 1), Err(Breach::TooManyOld(category)));
    }
}

#[test]
fn a_rin_is_good_for_its_year_or_the_next_and_for_one_of_them() {
    let six = lot(Code::D6, 2026, 20);
    let used = |year| settle(year, OWED, GALLONS, NOTHING, &[six], &[all(six)]);
    let left = [7_900, 52_400, 64_200, 154_980].map(|k| k * PARTS);
    assert_eq!(used(2026).unwrap().carried(), left);
    assert_eq!(used(2027).unwrap().carried(), left);
    assert_eq!(used(2028), Err(Breach::Vintage(six.0)));
    assert_eq!(used(2025), Err(Breach::Vintage(six.0)));
    // What a year used up is not there for the next one.
    let half = Retired {
        rins: 13,
        ..all(six)
    };
    let mut account = settle(2026, [0; 4], GALLONS, NOTHING, &[six], &[half]).unwrap();
    assert_eq!(account.carried(), NOTHING);
    assert_eq!(account.lots()[&six.0], 7);
    let law = Law {
        year: 2027,
        standards: OWED,
        sources: Vec::new(),
    };
    account.open(&law, GALLONS).unwrap();
    let why = account.retire(&[Retired { rins: 8, ..half }]).unwrap_err();
    assert_eq!(why.breach, Breach::NotHeld(six.0));
    account.retire(&[Retired { rins: 7, ..half }]).unwrap();
    assert_eq!(account.lots()[&six.0], 0);
}

#[test]
fn a_year_may_end_short_once() {
    let codes = [Code::D3, Code::D4, Code::D5, Code::D6];
    let whole = obligation(OWED, GALLONS, NOTHING).map(|parts| (parts / PARTS) as u64);
    for (category, rins) in whole.into_iter().enumerate() {
        // Each category is met with RINs of its own, and one of them lacks a hundred.
        let year = |year: u16, carried: Parts, lack: u64, more: u64| {
            let mut lots = Vec::new();
            let mut retired = Vec::new();
            for (place, (code, rins)) in codes.into_iter().zip(whole).enumerate() {
                let one = lot(code, year, rins + 100);
                let mut toward = [false; 4];
                toward[place] = true;
                let here = place == category;
                let rins = if here { rins - lack + more } else { rins };
                lots.push(one);
                retired.push(Retired {
                    rins,
                    toward,
                    ..all(one)
                });
            }
            short(year, carried, &lots, &retired)
        };
        let first = year(2026, NOTHING, 100, 0).unwrap();
        let mut expected = NOTHING;
        expected[category] = 100 * PARTS;
        assert_eq!(first, expected);
        // The next year owes its own and what was left over, and may lack nothing of either.
        let owed = obligation(OWED, GALLONS, first);
        assert_eq!(owed[category], u128::from(rins + 100) * PARTS);
        assert_eq!(year(2027, first, 0, 100), Ok(NOTHING));
        let again = Err(Breach::DeficitAgain(category));
        assert_eq!(year(2027, first, 0, 99), again);
    }
}

#[test]
fn a_rin_is_spent_once_and_a_d7_must_choose() {
    // One RIN each of cellulosic biofuel and of diesel, and two in all, for one gallon.
    let both = [10_000, 10_000, 20_000, 20_000];
    let lots = [lot(Code::D7, 2026, 1), lot(Code::D5, 2026, 1)];
    let [as_cellulosic, five] = lots.map(all);
    let close = |retired: &[Retired]| {
        settle(2026, both, 1, NOTHING, &lots, retired).map(|account| account.carried())
    };
    let twice = Retired {
        toward: [true; 4],
        ..as_cellulosic
    };
    assert_eq!(close(&[twice, five]), Err(Breach::BothWays(lots[0].0)));
    assert_eq!(
        close(&[as_cellulosic, five, as_cellulosic]),
        Err(Breach::NotHeld(lots[0].0))
    );
    let wrong = Retired {
        toward: Use::D4.serves(),
        ..five
    };
    let ineligible = Breach::Ineligible {
        lot: lots[1].0,
        category: 1,
    };
    assert_eq!(close(&[as_cellulosic, wrong]), Err(ineligible));
    // One way or the other, each is allowed, and the other category stays short.
    let as_diesel = Retired {
        toward: Use::D4.serves(),
        ..as_cellulosic
    };
    assert_eq!(close(&[as_cellulosic, five]), Ok([0, PARTS, 0, 0]));
    assert_eq!(close(&[as_diesel, five]), Ok([PARTS, 0, 0, 0]));
    let nowhere = lot(Code::D5, 2025, 1);
    assert_eq!(close(&[all(nowhere)]), Err(Breach::NotHeld(nowhere.0)));
    // Two of them, each counted its own way, serve both.
    let pair = [lot(Code::D7, 2026, 2)];
    let ways = [as_cellulosic, as_diesel];
    let done = settle(2026, both, 1, NOTHING, &pair, &ways).unwrap();
    assert_eq!(done.carried(), NOTHING);
}

#[test]
fn what_is_bought_cheapest_also_settles_the_year() {
    let mut dice = Dice(30);
    for _ in 0..2_000 {
        let mut owed: Standards = std::array::from_fn(|_| dice.below(2_000) as u16);
        owed.sort_unstable();
        let rins_only = Prices {
            waiver: None,
            ..dice.prices(40_000)
        };
        let found = cheapest(owed, rins_only).unwrap();
        // For 10,000 gallons each number of a standard is one RIN.
        let buys = found.buys.iter().enumerate();
        let bought = buys.map(|(place, (code, rins))| {
            let kind = match code {
                Use::D3 => Code::D3,
                Use::D4 => Code::D4,
                Use::D5 => Code::D5,
                Use::D6 => Code::D6,
                Use::D7AsCellulosic | Use::D7AsDiesel | Use::D7AsAdvanced => Code::D7,
                Use::WaiverCredit => unreachable!("nobody offers one"),
            };
            let (mut lot, rins) = lot(kind, 2026, u64::from(*rins));
            lot.number = place as u32;
            let toward = code.serves();
            ((lot, rins), Retired { lot, rins, toward })
        });
        let (lots, retired): (Vec<_>, Vec<_>) = bought.unzip();
        let done = settle(2026, owed, 10_000, NOTHING, &lots, &retired).unwrap();
        assert_eq!(done.carried(), NOTHING);
        assert!(done.lots().values().all(|rins| *rins == 0));
        assert_eq!(done.retired().len(), retired.len());
    }
}
