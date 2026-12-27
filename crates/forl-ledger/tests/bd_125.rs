//! BD-125, first slice: a month of movements in the books, sent twice, taken back and played again.

use forl_ledger::{Account, Balance, Cause, FG_PER_TON, Journal, LedgerError, Movement, Posted};
use forl_tankage::{SimTimeNs, TankId, UnitId};

const TON: u128 = FG_PER_TON as u128;
const DAY: i64 = 86_400_000_000_000;

fn tank(number: u8) -> TankId {
    TankId::parse(&format!("toy/TK-{number}")).unwrap()
}

fn unit() -> UnitId {
    UnitId::parse("toy/CDU-1").unwrap()
}

/// Crude in tank 1 at 480.00 a ton, diesel in tank 2 at 710.00, heavy oil in tank 3 at 430.01.
fn books() -> Journal {
    Journal::open([
        (tank(1), 48_000, 1_000 * TON),
        (tank(2), 71_000, 0),
        (tank(3), 43_001, 7),
    ])
    .unwrap()
}

/// A ship, two hours of the unit, a sale, a regrade and an invoice, in odd masses.
fn movements() -> Vec<Movement> {
    let hour = |crude, diesel, heavy| {
        [
            Movement::Charge {
                tank: tank(1),
                unit: unit(),
                mass_fg: crude,
            },
            Movement::Rundown {
                unit: unit(),
                tank: tank(2),
                mass_fg: diesel,
            },
            Movement::Rundown {
                unit: unit(),
                tank: tank(3),
                mass_fg: heavy,
            },
        ]
    };
    let mut all = vec![Movement::Receipt {
        tank: tank(1),
        mass_fg: 500 * TON + 1,
        paid: 23_500_000,
    }];
    all.extend(hour(300 * TON + 11, 170 * TON / 3, 120 * TON / 7));
    all.extend(hour(299 * TON + 5, 169 * TON / 3, 121 * TON / 7));
    all.push(Movement::Transfer {
        from: tank(2),
        to: tank(3),
        mass_fg: TON / 9,
    });
    all.push(Movement::Lifting {
        tank: tank(2),
        mass_fg: 100 * TON + 3,
        paid: 7_350_001,
    });
    all.push(Movement::Expense { paid: 12_345 });
    all
}

fn post_all(books: &mut Journal) {
    for (number, movement) in (0..).zip(movements()) {
        let at = SimTimeNs(DAY * number as i64);
        assert_eq!(books.post(number, at, movement), Ok(Posted::Now));
    }
}

/// Mass and money add up to nothing, in every entry and in all accounts, and each tank is worth what it holds.
fn sound(books: &Journal) {
    for (number, entry) in books.entries() {
        let sum = |of: fn(&forl_ledger::Leg) -> i128| entry.legs.iter().map(of).sum::<i128>();
        assert_eq!(
            (sum(|leg| leg.mass_fg), sum(|leg| leg.minor)),
            (0, 0),
            "{number}"
        );
    }
    let total = |of: fn(&Balance) -> i128| books.balances().map(|(_, b)| of(b)).sum::<i128>();
    assert_eq!((total(|b| b.mass_fg), total(|b| b.minor)), (0, 0));
    for (number, price) in [(1, 48_000), (2, 71_000), (3, 43_001)] {
        let holds = books.balance(&Account::Stock(tank(number)));
        assert_eq!(holds.minor, (holds.mass_fg * price).div_euclid(FG_PER_TON));
    }
}

#[test]
fn a_month_closes_by_tank_and_to_the_cent() {
    let mut books = books();
    post_all(&mut books);
    sound(&books);
    // Worked out by hand from the movements alone.
    let holds = |number| books.balance(&Account::Stock(tank(number))).mass_fg;
    assert_eq!(
        holds(1),
        signed(1_000 * TON + 500 * TON + 1 - 300 * TON - 11 - 299 * TON - 5)
    );
    assert_eq!(
        holds(2),
        signed(170 * TON / 3 + 169 * TON / 3 - TON / 9 - 100 * TON - 3)
    );
    assert_eq!(
        holds(3),
        signed(7 + 120 * TON / 7 + 121 * TON / 7 + TON / 9)
    );
    // What the unit has not given back is what went up the stack.
    let kept = books.balance(&Account::Unit(unit()));
    let made = 170 * TON / 3 + 169 * TON / 3 + 120 * TON / 7 + 121 * TON / 7;
    assert_eq!(
        kept,
        Balance {
            mass_fg: signed(599 * TON + 16 - made),
            minor: 0
        }
    );
    let cash = books.balance(&Account::Cash).minor;
    assert_eq!(cash, 7_350_001 - 23_500_000 - 12_345);
    // Richer by the cash and by what the tanks gained.
    let worth = |number| books.balance(&Account::Stock(tank(number))).minor;
    let opened = 1_000 * 48_000;
    assert_eq!(
        books.earned(),
        cash + worth(1) + worth(2) + worth(3) - opened
    );
}

fn signed(mass: u128) -> i128 {
    i128::try_from(mass).unwrap()
}

#[test]
fn causes_say_where_the_money_came_from() {
    let mut books = books();
    let ship = Movement::Receipt {
        tank: tank(1),
        mass_fg: 100 * TON,
        paid: 4_700_000,
    };
    books.post(1, SimTimeNs(0), ship).unwrap();
    let cause = |books: &Journal, cause| -books.balance(&Account::Result(cause)).minor;
    // 100 t at 480.00 for 470.00 a ton.
    assert_eq!(cause(&books, Cause::Buying), 100_000);
    let made = Movement::Rundown {
        unit: unit(),
        tank: tank(2),
        mass_fg: 10 * TON,
    };
    books.post(2, SimTimeNs(1), made).unwrap();
    assert_eq!(cause(&books, Cause::Making), 710_000);
    let sale = Movement::Lifting {
        tank: tank(2),
        mass_fg: 4 * TON,
        paid: 4 * 70_000,
    };
    books.post(3, SimTimeNs(2), sale).unwrap();
    assert_eq!(cause(&books, Cause::Selling), -4_000);
    let mixed = Movement::Transfer {
        from: tank(2),
        to: tank(3),
        mass_fg: TON,
    };
    books.post(4, SimTimeNs(3), mixed).unwrap();
    // A ton at 710.00 becomes one at 430.01.
    assert_eq!(cause(&books, Cause::Regrading), 43_001 - 71_000);
    let causes = [
        Cause::Buying,
        Cause::Making,
        Cause::Selling,
        Cause::Regrading,
        Cause::Spending,
    ];
    assert_eq!(
        causes.map(|of| cause(&books, of)).iter().sum::<i128>(),
        books.earned()
    );
}

#[test]
fn a_movement_that_is_sent_twice_is_journaled_once() {
    let mut books = books();
    post_all(&mut books);
    let before = books.clone();
    for (number, movement) in (0..).zip(movements()) {
        let at = SimTimeNs(DAY * number as i64);
        assert_eq!(books.post(number, at, movement), Ok(Posted::Before));
    }
    assert_eq!(books, before);
    // The same number with anything else in it is another movement.
    let other = Movement::Expense { paid: 12_346 };
    let last = movements().len() as u64 - 1;
    let at = SimTimeNs(DAY * last as i64);
    assert_eq!(books.post(last, at, other), Err(LedgerError::Taken(last)));
    let late = books.post(last, SimTimeNs(0), Movement::Expense { paid: 12_345 });
    assert_eq!(late, Err(LedgerError::Taken(last)));
    assert_eq!(books, before);
}

#[test]
fn what_is_taken_back_leaves_no_cent_behind() {
    let mut books = books();
    post_all(&mut books);
    let count = movements().len() as u64;
    let after = SimTimeNs(DAY * 40);
    // Not in the order in which they came: the sale goes back into the tank before the hours are taken out of it.
    let order = [8, 7, 6, 9, 5, 4, 3, 2, 1, 0];
    for (k, reverses) in (0..).zip(order) {
        assert_eq!(
            books.reverse(count + k, after, reverses),
            Ok(Posted::Now),
            "{reverses}"
        );
        sound(&books);
    }
    assert_eq!(books.earned(), 0);
    for (account, balance) in books.balances() {
        let untouched = self::books().balance(account);
        assert_eq!(*balance, untouched, "{account:?}");
    }
    assert_eq!(books.entries().count() as u64, 2 * count);
    assert_eq!(books.balance(&Account::Result(Cause::Rounding)).minor, 0);
    // Sent again it is no second reversal, and nothing goes back twice.
    let same = books.clone();
    assert_eq!(books.reverse(count, after, 8), Ok(Posted::Before));
    assert_eq!(
        books.reverse(99, after, 8),
        Err(LedgerError::NotToReverse(8))
    );
    assert_eq!(
        books.reverse(99, after, count),
        Err(LedgerError::NotToReverse(count))
    );
    assert_eq!(
        books.reverse(99, after, 77),
        Err(LedgerError::NotToReverse(77))
    );
    assert_eq!(books, same);
}

/// In a thousand orders that dice choose. An order in which a tank would run dry is refused on the way, and does not count.
#[test]
fn whatever_the_order_no_cent_is_left_behind() {
    let opened = books();
    let mut full = opened.clone();
    post_all(&mut full);
    let count = movements().len() as u64;
    let mut dice = 1u64;
    let (mut done, mut with_a_cent) = (0, 0);
    for _ in 0..1_000 {
        let mut order: Vec<u64> = (0..count).collect();
        for k in (1..order.len()).rev() {
            dice = dice.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            order.swap(k, (dice >> 33) as usize % (k + 1));
        }
        let mut books = full.clone();
        let mut cents = 0;
        let all = (count..).zip(order).try_for_each(|(number, reverses)| {
            books.reverse(number, SimTimeNs(DAY * 40), reverses)?;
            cents += books.balance(&Account::Result(Cause::Rounding)).minor.abs();
            Ok(())
        });
        match all {
            Ok(()) => {
                sound(&books);
                assert_eq!(books.earned(), 0);
                for (account, balance) in books.balances() {
                    assert_eq!(*balance, opened.balance(account), "{account:?}");
                }
                done += 1;
                with_a_cent += u32::from(cents > 0);
            }
            Err(LedgerError::Short { .. }) => {}
            Err(why) => panic!("{why}"),
        }
    }
    println!("{done} orders went through, {with_a_cent} of them with a cent under way");
    assert!(done > 100 && with_a_cent > 30, "{done} {with_a_cent}");
}

/// Two movements of six tenths of a cent. Together they are worth one, and each alone nothing.
#[test]
fn a_cent_between_two_movements_goes_back_to_where_it_came_from() {
    let mut books = Journal::open([(tank(1), 48_000, 0)]).unwrap();
    let mass_fg = TON / 48_000 * 6 / 10;
    let made = Movement::Rundown {
        unit: unit(),
        tank: tank(1),
        mass_fg,
    };
    let given = Movement::Receipt {
        tank: tank(1),
        mass_fg,
        paid: 0,
    };
    books.post(1, SimTimeNs(0), made).unwrap();
    books.post(2, SimTimeNs(0), given).unwrap();
    let result = |books: &Journal, cause| books.balance(&Account::Result(cause)).minor;
    assert_eq!(result(&books, Cause::Making), 0);
    assert_eq!(result(&books, Cause::Buying), -1);
    books.reverse(3, SimTimeNs(1), 1).unwrap();
    assert_eq!(result(&books, Cause::Rounding), 1);
    books.reverse(4, SimTimeNs(1), 2).unwrap();
    for cause in [Cause::Making, Cause::Buying, Cause::Rounding] {
        assert_eq!(result(&books, cause), 0, "{cause:?}");
    }
}

#[test]
fn what_cannot_be_leaves_the_books_as_they_were() {
    let mut books = books();
    let before = books.clone();
    let sale = |number, mass_fg| Movement::Lifting {
        tank: tank(number),
        mass_fg,
        paid: 1,
    };
    let short = books.post(1, SimTimeNs(0), sale(1, 1_000 * TON + 1));
    let holds = signed(1_000 * TON);
    assert_eq!(
        short,
        Err(LedgerError::Short {
            tank: tank(1),
            holds_fg: holds,
            asked_fg: holds + 1
        })
    );
    let nowhere = books.post(1, SimTimeNs(0), sale(4, 1));
    assert_eq!(nowhere, Err(LedgerError::Tank(tank(4))));
    let itself = Movement::Transfer {
        from: tank(1),
        to: tank(1),
        mass_fg: 1,
    };
    assert_eq!(
        books.post(1, SimTimeNs(0), itself),
        Err(LedgerError::SameTank(tank(1)))
    );
    let too_much = Movement::Receipt {
        tank: tank(1),
        mass_fg: u128::MAX,
        paid: 0,
    };
    assert_eq!(
        books.post(1, SimTimeNs(0), too_much),
        Err(LedgerError::Overflow)
    );
    // Money at the edge of what a whole number of 128 bits holds.
    for paid in [i128::MIN, -i128::MAX] {
        let too_dear = Movement::Receipt {
            tank: tank(1),
            mass_fg: TON,
            paid,
        };
        let why = books.post(1, SimTimeNs(0), too_dear);
        assert_eq!(why, Err(LedgerError::Overflow), "{paid}");
    }
    assert_eq!(books, before);
    let twice = Journal::open([(tank(1), 1, 0), (tank(1), 2, 0)]);
    assert_eq!(twice, Err(LedgerError::Tank(tank(1))));
}

#[test]
fn the_same_month_has_the_same_head_and_any_change_another() {
    let [mut first, mut second] = [books(), books()];
    post_all(&mut first);
    post_all(&mut second);
    assert_eq!(first.head(), second.head());
    let mut heads = vec![first.head()];
    for changed in 0..movements().len() {
        let mut other = books();
        for (number, mut movement) in (0..).zip(movements()) {
            if number as usize == changed {
                match &mut movement {
                    Movement::Receipt { mass_fg, .. }
                    | Movement::Charge { mass_fg, .. }
                    | Movement::Rundown { mass_fg, .. }
                    | Movement::Transfer { mass_fg, .. }
                    | Movement::Lifting { mass_fg, .. } => *mass_fg -= 1,
                    Movement::Expense { paid } => *paid += 1,
                }
            }
            let at = SimTimeNs(DAY * number as i64);
            other.post(number, at, movement).unwrap();
        }
        heads.push(other.head());
    }
    // The same movements on another opening or another price list are other books too.
    for (standard, holds) in [(48_000, 1_000 * TON + 1), (48_001, 1_000 * TON)] {
        let tanks = [
            (tank(1), standard, holds),
            (tank(2), 71_000, 0),
            (tank(3), 43_001, 7),
        ];
        let mut other = Journal::open(tanks).unwrap();
        post_all(&mut other);
        heads.push(other.head());
    }
    heads.sort();
    heads.dedup();
    assert_eq!(heads.len(), 3 + movements().len());
    // In which order the tanks are named does not matter.
    let mut other = Journal::open([
        (tank(3), 43_001, 7),
        (tank(1), 48_000, 1_000 * TON),
        (tank(2), 71_000, 0),
    ])
    .unwrap();
    post_all(&mut other);
    assert_eq!(other, first);
    assert_eq!(other.head(), first.head());
    let opened = first.opening().iter().map(|leg| (leg.mass_fg, leg.minor));
    let opened = opened.fold((0, 0), |sum, leg| (sum.0 + leg.0, sum.1 + leg.1));
    assert_eq!(opened, (0, 0));
}

/// However many small sales there are, the tank stays worth what it holds.
#[test]
fn ten_thousand_small_sales_do_not_pile_up_their_rounding() {
    let mut books = books();
    for number in 0..10_000 {
        let sale = Movement::Lifting {
            tank: tank(1),
            mass_fg: TON / 70_001,
            paid: 0,
        };
        books.post(number, SimTimeNs(number as i64), sale).unwrap();
    }
    let left = signed(1_000 * TON - 10_000 * (TON / 70_001));
    let worth = books.balance(&Account::Stock(tank(1))).minor;
    assert_eq!(worth, (left * 48_000).div_euclid(FG_PER_TON));
    assert_eq!(books.earned(), worth - 1_000 * 48_000);
}
