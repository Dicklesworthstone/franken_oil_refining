//! BD-139, first slice: dated rules, the cheapest way to meet the renewable fuel obligation, and the limits that no price can buy.

use forl_rulebook::rfs::{
    Breach, Cheapest, Closed, Code, Lot, PARTS, Parts, PriceOutsideDomain, Prices, Retired,
    Standards, Use, cheapest, obligation, settle, standards,
};
use forl_rulebook::{BookError, Edition, RuleError, Rulebook, Status, day};
use forl_types::UtcInstant;

/// The plan's made-up card of section 30.4: $3.00, $2.00, $1.95 and $1.20.
const TOY: Prices = Prices {
    d3: 30_000,
    d4: 20_000,
    d5: 19_500,
    d6: 12_000,
    d7: None,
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

#[test]
fn the_percentages_are_the_ones_in_print() {
    let book = standards();
    let mut rows = book.editions().iter();
    for line in PRINTED.trim().lines() {
        let mut words = line.split_whitespace();
        let mut date = words.next().unwrap().split('-');
        let [y, m, d] = std::array::from_fn(|_| date.next().unwrap().parse().unwrap());
        let edition = rows.next().unwrap();
        assert_eq!(edition.published, day(y, m, d), "{line}");
        assert_eq!(edition.param, words.next().unwrap().parse::<u16>().unwrap());
        let numbers = words.map(|word| word.replace('.', "").parse::<u16>().unwrap());
        assert_eq!(edition.value[..], numbers.collect::<Vec<_>>(), "{line}");
        assert_eq!(edition.governs_from, day(i64::from(edition.param), 1, 1));
    }
    assert!(rows.next().is_none());
}

#[test]
fn nobody_reads_a_rule_before_it_is_published() {
    let book = standards();
    let made = day(2026, 3, 1);
    let print = day(2026, 4, 1);
    // On the day before the rule was printed nobody could know what the gallons of March 2026 would owe. From that day on everybody could.
    let before = UtcInstant(print.0 - 1);
    assert_eq!(
        book.at(&2026, made, before),
        Err(RuleError::NotYetKnown(2026, print))
    );
    let known = book.at(&2026, made, print).unwrap();
    assert_eq!(known.value, [79, 524, 642, 1550]);
    // The first number of 2025 was lowered after the year was over and before it had to be settled. So it matters who asks when, and not when the gallons were made.
    let made = day(2025, 5, 1);
    let then = book.at(&2025, made, before).unwrap();
    let now = book.at(&2025, made, print).unwrap();
    assert_eq!((then.value[0], now.value[0]), (81, 71));
    assert!(now.source.starts_with("91 FR 16388"));
    // What the book does not have is no zero, and nobody made gallons of 2026 in 2025.
    assert_eq!(book.at(&2019, made, print), Err(RuleError::Missing(2019)));
    let early = UtcInstant(day(2026, 1, 1).0 - 1);
    let first = day(2026, 1, 1);
    assert_eq!(
        book.at(&2026, early, print),
        Err(RuleError::NotYetGoverned(2026, first))
    );
    assert!(book.at(&2026, first, print).is_ok());
}

#[test]
fn a_proposal_never_governs_and_a_later_rule_does() {
    let one = |value, published, governs_from, status| Edition {
        param: "toy",
        value,
        published,
        governs_from,
        status,
        source: "made up",
    };
    let first = one(1, day(2025, 1, 1), day(2025, 2, 1), Status::Final);
    let proposal = one(2, day(2026, 1, 1), day(2026, 1, 1), Status::Proposed);
    let second = one(3, day(2026, 2, 1), day(2026, 7, 1), Status::Final);
    let correction = one(4, day(2026, 3, 1), day(2026, 7, 1), Status::Final);
    let book = Rulebook::new([
        correction.clone(),
        proposal.clone(),
        second.clone(),
        first.clone(),
    ])
    .unwrap();
    let at = |done, known| book.at(&"toy", done, known).unwrap().value;
    let (june, july) = (day(2026, 6, 30), day(2026, 7, 1));
    assert_eq!(at(july, day(2026, 1, 15)), 1);
    assert_eq!(at(july, day(2026, 2, 15)), 3);
    assert_eq!(at(july, day(2026, 3, 15)), 4);
    assert_eq!(at(june, day(2026, 3, 15)), 1);
    let only = Rulebook::new([proposal]).unwrap();
    assert_eq!(only.at(&"toy", july, july), Err(RuleError::Missing("toy")));
    let twice = one(9, second.published, second.governs_from, Status::Final);
    assert_eq!(Rulebook::new([second, twice]), Err(BookError::Twice("toy")));
    let nameless = Edition {
        source: " ",
        ..first
    };
    assert_eq!(Rulebook::new([nameless]), Err(BookError::NoSource("toy")));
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

    let real = standards();
    let end = day(2026, 12, 31);
    let owed = real.at(&2026, end, end).unwrap().value;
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
        let [d3, d4, d5, d6, d7] = std::array::from_fn(|_| price());
        let d7 = (self.below(2) == 0).then_some(d7);
        Prices { d3, d4, d5, d6, d7 }
    }
}

/// The least that any purchase of up to three RINs of each use costs, found by trying them all.
fn tried(owed: Standards, prices: Prices) -> i64 {
    let mut least = i64::MAX;
    for number in 0..4u32.pow(7) {
        let mut met = [0u16; 4];
        let mut cost = Some(0);
        for (place, code) in Use::ALL.into_iter().enumerate() {
            let rins = (number >> (2 * place)) & 3;
            if rins == 0 {
                continue;
            }
            for (sum, serves) in met.iter_mut().zip(code.serves()) {
                *sum += rins as u16 * u16::from(serves);
            }
            cost = cost
                .zip(prices.of(code))
                .map(|(sum, price)| sum + i64::from(price) * i64::from(rins));
        }
        if met.iter().zip(owed).all(|(met, owed)| *met >= owed) {
            least = least.min(cost.unwrap_or(i64::MAX));
        }
    }
    least
}

#[test]
fn nothing_cheaper_is_found_by_trying_everything() {
    let mut dice = Dice(139);
    let mut sevens = 0;
    for _ in 0..400 {
        // Any four numbers, also ones that no law would write, such as a total below the advanced one.
        let owed: Standards = std::array::from_fn(|_| dice.below(4) as u16);
        let prices = dice.prices(6);
        let found = cheapest(owed, prices).unwrap();
        assert_eq!(found.cost, tried(owed, prices), "{owed:?} {prices:?}");
        assert!(found.proved(owed, prices), "{owed:?} {prices:?} {found:?}");
        let seven = |buy: &(Use, u32)| buy.0 >= Use::D7AsCellulosic;
        sevens += usize::from(found.buys.iter().any(seven));
    }
    assert!(sevens > 50, "D7 was bought in {sevens} cases only");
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
    assert_eq!(
        cheapest([60, 450, 600, 1400], below),
        Err(PriceOutsideDomain(Use::D6))
    );
    let free = Prices {
        d3: 0,
        d4: 0,
        d5: 0,
        d6: 0,
        d7: None,
    };
    assert_eq!(cheapest([60, 450, 600, 1400], free).unwrap().cost, 0);
}

const NOTHING: Parts = [0; 4];
/// A million gallons in 2026 owe 7,900 cellulosic RINs, 52,400 of diesel, 64,200 advanced and 155,000 in all.
const GALLONS: u64 = 1_000_000;
const OWED: Standards = [79, 524, 642, 1550];

fn lot(code: Code, year: u16, rins: u64) -> Lot {
    Lot { code, year, rins }
}

/// All of a lot, counted toward everything that its code serves.
fn all(lots: &[Lot], place: usize) -> Retired {
    let toward = match lots[place].code {
        Code::D3 | Code::D7 => Use::D3.serves(),
        Code::D4 => Use::D4.serves(),
        Code::D5 => Use::D5.serves(),
        Code::D6 => Use::D6.serves(),
    };
    Retired {
        lot: place,
        rins: lots[place].rins,
        toward,
    }
}

fn every(lots: &[Lot]) -> Vec<Retired> {
    (0..lots.len()).map(|place| all(lots, place)).collect()
}

/// What is short after a year of `GALLONS`, or why it cannot be closed.
fn short(year: u16, carried: Parts, lots: &[Lot], retired: &[Retired]) -> Result<Parts, Breach> {
    settle(year, OWED, GALLONS, carried, lots, retired).map(|closed| closed.short)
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
            let retired = [0, 1].map(|place| Retired {
                toward,
                ..all(&lots, place)
            });
            short(2026, NOTHING, &lots, &retired).map(|short| short[category])
        };
        assert_eq!(year(0), Ok(0));
        assert_eq!(year(rins / 5), Ok(0));
        assert_eq!(year(rins / 5 + 1), Err(Breach::TooManyOld(category)));
    }
}

#[test]
fn a_rin_is_good_for_its_year_or_the_next_and_for_one_of_them() {
    let used = |year| {
        let lots = [lot(Code::D6, 2026, 20)];
        settle(year, OWED, GALLONS, NOTHING, &lots, &every(&lots))
    };
    let left = [7_900, 52_400, 64_200, 154_980].map(|k| k * PARTS);
    assert_eq!(used(2026).unwrap().short, left);
    assert_eq!(used(2027).unwrap().short, left);
    assert_eq!(used(2028), Err(Breach::Vintage(0)));
    assert_eq!(used(2025), Err(Breach::Vintage(0)));
    // What a year used up is not there for the next one.
    let lots = [lot(Code::D6, 2026, 20)];
    let half = Retired {
        rins: 13,
        ..all(&lots, 0)
    };
    let nobody = [0; 4];
    let closed = settle(2026, nobody, GALLONS, NOTHING, &lots, &[half]).unwrap();
    assert_eq!(
        closed,
        Closed {
            short: NOTHING,
            lots: vec![lot(Code::D6, 2026, 7)]
        }
    );
    let next = |rins| {
        let retired = [Retired { rins, ..half }];
        let lots = &closed.lots;
        settle(2027, OWED, GALLONS, NOTHING, lots, &retired).map(|closed| closed.lots[0].rins)
    };
    assert_eq!(next(7), Ok(0));
    assert_eq!(next(8), Err(Breach::Twice(0)));
}

#[test]
fn a_year_may_end_short_once() {
    let codes = [Code::D3, Code::D4, Code::D5, Code::D6];
    let whole = obligation(OWED, GALLONS, NOTHING).map(|parts| (parts / PARTS) as u64);
    for (category, rins) in whole.into_iter().enumerate() {
        // Each category is met with RINs of its own, and one of them lacks a hundred.
        let year = |year: u16, carried: Parts, lack: u64, more: u64| {
            let lots: Vec<Lot> = codes
                .into_iter()
                .zip(whole)
                .map(|(code, rins)| lot(code, year, rins + 100))
                .collect();
            let retired: Vec<Retired> = (0..4)
                .map(|place| {
                    let mut toward = [false; 4];
                    toward[place] = true;
                    let here = place == category;
                    let rins = whole[place] - if here { lack } else { 0 };
                    let rins = rins + if here { more } else { 0 };
                    Retired {
                        lot: place,
                        rins,
                        toward,
                    }
                })
                .collect();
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
    let as_cellulosic = all(&lots, 0);
    let five = all(&lots, 1);
    let close = |retired: &[Retired]| {
        settle(2026, both, 1, NOTHING, &lots, retired).map(|closed| closed.short)
    };
    let twice = Retired {
        toward: [true; 4],
        ..as_cellulosic
    };
    assert_eq!(close(&[twice, five]), Err(Breach::BothWays(0)));
    assert_eq!(
        close(&[as_cellulosic, five, as_cellulosic]),
        Err(Breach::Twice(0))
    );
    let wrong = Retired {
        toward: Use::D4.serves(),
        ..five
    };
    let ineligible = Breach::Ineligible {
        lot: 1,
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
    let nowhere = Retired { lot: 2, ..five };
    assert_eq!(close(&[nowhere]), Err(Breach::NoSuchLot(2)));
}

#[test]
fn what_is_bought_cheapest_also_settles_the_year() {
    let mut dice = Dice(30);
    for _ in 0..2_000 {
        let mut owed: Standards = std::array::from_fn(|_| dice.below(2_000) as u16);
        owed.sort_unstable();
        let found = cheapest(owed, dice.prices(40_000)).unwrap();
        // For 10,000 gallons each number of a standard is one RIN.
        let lots: Vec<Lot> = found
            .buys
            .iter()
            .map(|(code, rins)| {
                let code = match code {
                    Use::D3 => Code::D3,
                    Use::D4 => Code::D4,
                    Use::D5 => Code::D5,
                    Use::D6 => Code::D6,
                    Use::D7AsCellulosic | Use::D7AsDiesel | Use::D7AsAdvanced => Code::D7,
                };
                lot(code, 2026, u64::from(*rins))
            })
            .collect();
        let retired: Vec<Retired> = found
            .buys
            .iter()
            .enumerate()
            .map(|(place, (code, rins))| Retired {
                lot: place,
                rins: u64::from(*rins),
                toward: code.serves(),
            })
            .collect();
        let closed = settle(2026, owed, 10_000, NOTHING, &lots, &retired).unwrap();
        assert_eq!(closed.short, NOTHING);
        assert!(closed.lots.iter().all(|lot| lot.rins == 0));
    }
}
