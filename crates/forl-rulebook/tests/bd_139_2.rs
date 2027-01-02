//! BD-139.2: the fuel obligation's edition, cost, account and incidence, and the registered refusal of everything that they do not take.

use forl_qty::Rational;
use forl_rulebook::day;
use forl_rulebook::gazette::{NoRule, Proposition, RulePack};
use forl_rulebook::rfs::{
    BARREL, Breach, Code, Incidence, IncidenceBasis, Law, PARTS, Parts, PriceOutsideDomain, Prices,
    ProductPrice, Refused, Retired, RfsAccount, RinLotId, Standards, Use, cheapest, law, pack,
};
use forl_types::{Refusal, UtcInstant};
use std::num::NonZeroU128;

const PACK: &str = include_str!("../packs/rfs-2025-2027.json");
const NOTHING: Parts = [0; 4];
/// Later than every rule of the pack.
const NOW: UtcInstant = UtcInstant(i64::MAX);

fn usd(cents: i128) -> Rational {
    Rational::new(cents, NonZeroU128::new(100).unwrap())
}

/// Code, key or subcase, exit and remedy.
fn said(refusal: &Refusal) -> (u16, &str, u8, &str) {
    let name = refusal.subcase().unwrap_or(refusal.key());
    assert_eq!(refusal.raised_by(), "forl-rulebook");
    let (code, exit) = (refusal.code().value(), refusal.exit().value());
    (code, name, exit, refusal.fix().key())
}

#[test]
fn edition_2026_fixture() {
    let book = pack().unwrap();
    let owed = law(&book, 2026, NOW).unwrap().standards;
    assert_eq!(owed, [79, 524, 642, 1550]);
    // 170,000 barrels a day owe 1,106,700 RINs a day, and at the plan's made-up prices $12.432714 a barrel.
    let a_day = 170_000 * BARREL * i128::from(owed[3]) / 10_000;
    assert_eq!(a_day, 1_106_700);
    let card = Prices::usd(["3.00", "1.95", "1.95", "1.79"], None, None).unwrap();
    let cost = cheapest(owed, card).unwrap();
    assert_eq!(cost.micro_usd_a_barrel(), 12_432_714);
    let exact = NonZeroU128::new(1_000_000).unwrap();
    assert_eq!(cost.usd_a_barrel(), Rational::new(12_432_714, exact));

    // The proposal of 16 October 2026 (91 FR 65699). Its number here is made up; what counts is that it is a proposal.
    let first = "    {\"id\": \"RED-RFS-US-20250101-1\"";
    assert_eq!(PACK.matches(first).count(), 1);
    let proposed = |proposed: bool| {
        let row = format!(
            "    {{\"id\": \"RED-RFS-US-20261101-1\", \"program\": \"RFS\", \"jurisdiction\": \"US\", \"param\": \"total\", \"value\": {{\"kind\": \"figure\", \
             \"figure\": \"15.00\", \"unit\": \"pct\"}}, \"effective\": \"2026-11-01\", \"retroactive_to\": \"2026-01-01\", \"until\": \"2027-01-01\", \
             \"announced\": \"2026-10-16\", \"document\": \"91 FR 65699 of 2026-10-16\", \"paragraph\": \"made up\", \"reading\": \"made up\", \
             \"proposed\": {proposed}, \"supersedes\": [\"RED-RFS-US-20260615-5\"]}},\n{first}"
        );
        RulePack::parse(&PACK.replace(first, &row)).unwrap()
    };
    let read = |book: &RulePack| law(book, 2026, NOW).unwrap().standards;
    assert_eq!(read(&proposed(true)), owed);
    // Had it been final, it would govern.
    assert_eq!(read(&proposed(false)), [79, 524, 642, 1500]);
}

/// A standard is for the whole year. What changes within the year and does not say for which gallons leaves nobody an answer.
#[test]
fn a_change_within_the_year_is_no_standard() {
    let total = Proposition::new("RFS", "US", "total");
    let first = "    {\"id\": \"RED-RFS-US-20250101-1\"";
    let row = format!(
        "    {{\"id\": \"RED-RFS-US-20261101-1\", \"program\": \"RFS\", \"jurisdiction\": \"US\", \"param\": \"total\", \"value\": {{\"kind\": \"figure\", \
         \"figure\": \"15.00\", \"unit\": \"pct\"}}, \"effective\": \"2026-11-01\", \"until\": \"2027-01-01\", \"announced\": \"2026-10-16\", \
         \"document\": \"made up\", \"paragraph\": \"made up\", \"reading\": \"made up\", \"supersedes\": [\"RED-RFS-US-20260615-5\"]}},\n{first}"
    );
    let book = RulePack::parse(&PACK.replace(first, &row)).unwrap();
    let both = ["RED-RFS-US-20260615-5", "RED-RFS-US-20261101-1"].map(String::from);
    let why = law(&book, 2026, NOW).unwrap_err();
    assert_eq!(why, NoRule::Conflict(total, both.into()));
    // The years beside it are not touched by it.
    assert_eq!(law(&book, 2027, NOW), law(&pack().unwrap(), 2027, NOW));

    // A court sets the standard aside in September, and nobody put another one in its place.
    let order = "\n  ],\n  \"acts\": [{\"id\": \"ACT-VACATE-9\", \"kind\": \"vacatur\", \"on\": \"RED-RFS-US-20260615-5\", \"effective\": \"2026-09-01\", \
        \"until\": null, \"announced\": \"2026-09-01\", \"document\": \"made up\", \"paragraph\": \"order\", \"reading\": \"made up\"}]\n}";
    let book = RulePack::parse(&PACK.replacen("\n  ]\n}", order, 1)).unwrap();
    let why = law(&book, 2026, NOW).unwrap_err();
    let wanted = NoRule::SetAside {
        edition: "RED-RFS-US-20260615-5".into(),
        act: "ACT-VACATE-9".into(),
    };
    assert_eq!(why, wanted);
}

#[test]
fn a_standard_that_is_no_share_is_none() {
    let change = |from: &str, to: &str| {
        assert!(PACK.contains(from), "{from}");
        let book = RulePack::parse(&PACK.replace(from, to)).unwrap();
        law(&book, 2026, NOW)
    };
    let known = "{\"kind\": \"figure\", \"figure\": \"15.50\", \"unit\": \"pct\"}";
    let as_figure = |figure: &str, unit: &str| {
        format!("{{\"kind\": \"figure\", \"figure\": \"{figure}\", \"unit\": \"{unit}\"}}")
    };
    // Fewer places say the same, and more places are not rounded away.
    let fewer = change(known, &as_figure("15.5", "pct")).unwrap();
    assert_eq!(fewer.standards[3], 1550);
    let whole = change(known, &as_figure("100", "pct")).unwrap();
    assert_eq!(whole.standards[3], 10_000);
    for (figure, unit) in [
        ("15.505", "pct"),
        ("100.01", "pct"),
        ("-15.50", "pct"),
        ("0.155", "frac"),
    ] {
        let why = change(known, &as_figure(figure, unit)).unwrap_err();
        let refusal = Refusal::try_from(&why).unwrap();
        let wanted = (812, "rule_parameter_missing", 3);
        let (code, name, exit, _) = said(&refusal);
        assert_eq!((code, name, exit), wanted, "{figure} {unit}");
        assert!(refusal.what().contains("RFS/US/total"));
    }
    let why = change(known, "{\"kind\": \"duty\", \"duty\": \"some\"}").unwrap_err();
    assert!(why.to_string().contains("RFS/US/total"));
}

#[test]
fn a_price_that_is_none_is_refused_before_anything_is_reckoned() {
    let card = |d6| Prices::usd(["3.00", "1.95", "1.95", d6], None, None);
    for bad in [
        "-0.01",
        "-0",
        "NaN",
        "inf",
        "",
        ".",
        ".5",
        "1.",
        "+1.79",
        " 1.79",
        "1,79",
        "1e1",
        "1.7.9",
        "1.79001",
        "214748.3648",
        "99999999999999999999",
    ] {
        let why = card(bad).unwrap_err();
        assert_eq!((why.code, why.said.as_str()), (Use::D6, bad));
        let refusal = Refusal::try_from(&why).unwrap();
        let wanted = (106, "credit_price_outside_domain", 3, "supply_input");
        assert_eq!(said(&refusal), wanted);
        assert!(refusal.what().contains(&why.said), "{bad}");
    }
    for (good, kept) in [
        ("0", 0),
        ("0.0", 0),
        ("1.79", 17_900),
        ("1.7901", 17_901),
        ("0.0001", 1),
        ("12", 120_000),
        ("214748.3647", i32::MAX),
    ] {
        assert_eq!(card(good).unwrap().d6, kept, "{good}");
    }
    // Each of the six is looked at.
    let one = |place: usize| {
        let mut usd = ["1"; 6];
        usd[place] = "-1";
        let [d3, d4, d5, d6, d7, waiver] = usd;
        let why = Prices::usd([d3, d4, d5, d6], Some(d7), Some(waiver));
        why.unwrap_err().code
    };
    let codes = [
        Use::D3,
        Use::D4,
        Use::D5,
        Use::D6,
        Use::D7AsAdvanced,
        Use::WaiverCredit,
    ];
    assert_eq!(std::array::from_fn(one), codes);
}

/// What depends on the cost is withheld with it: there is the reason in place of a number, and not a cost of nothing.
#[test]
fn withheld_propagation() {
    let owed = [79, 524, 642, 1550];
    let left = |d6| -> Result<_, PriceOutsideDomain> {
        let prices = Prices::usd(["3.00", "1.95", "1.95", d6], None, None)?;
        let cost = cheapest(owed, prices)?;
        let home = ProductPrice {
            usd: usd(9_000),
            basis: IncidenceBasis::Gross,
        };
        Ok(home.after_rins(cost.usd_a_barrel()))
    };
    let kept = left("1.79");
    let exact = NonZeroU128::new(1_000_000).unwrap();
    let wanted = Rational::new(90_000_000 - 12_432_714, exact);
    assert_eq!(kept, Ok(Ok(wanted)));
    assert_eq!(left("-0.01").unwrap_err().code, Use::D6);
}

#[test]
fn a_waiver_credit_is_bought_only_where_it_pays() {
    // The gallons of 2025, for which the EPA sells credits. A D3 for $3.00 also spares an advanced RIN for $1.95, so a credit pays below $1.05.
    let owed = law(&pack().unwrap(), 2025, NOW).unwrap().standards;
    let at = |waiver| {
        let prices = Prices::usd(["3.00", "1.95", "1.95", "1.79"], None, waiver).unwrap();
        let found = cheapest(owed, prices).unwrap();
        assert!(found.proved(owed, prices), "{waiver:?} {found:?}");
        found
    };
    let without = at(None);
    assert_eq!(at(Some("1.91")), without);
    assert_eq!(at(Some("1.05")).cost, without.cost);
    let with = at(Some("1.00"));
    assert_eq!(with.cost, without.cost - 71 * 500);
    assert!(with.buys.contains(&(Use::WaiverCredit, 71)));
    // The advanced RINs that the credits do not serve are bought beside them.
    let advanced: u32 = with
        .buys
        .iter()
        .filter(|buy| buy.0.serves()[2])
        .map(|buy| buy.1)
        .sum();
    assert_eq!(advanced, 431);
    // Where the two narrow categories alone are more than the total, the first fifty credits spare a D3 each and cost nothing else. The next thirty cost a D6 beside
    // them, and after that an advanced RIN.
    let most = [100, 700, 720, 750];
    let at = |waiver| {
        let prices = Prices::usd(["3.00", "1.95", "1.95", "1.79"], None, Some(waiver)).unwrap();
        cheapest(most, prices).unwrap().buys
    };
    let three = |rins, credits| {
        [
            (Use::D3, rins),
            (Use::D4, 700),
            (Use::WaiverCredit, credits),
        ]
    };
    assert_eq!(at("1.22"), three(50, 50));
    let mut four = three(20, 80).to_vec();
    four.insert(2, (Use::D6, 30));
    assert_eq!(at("1.20"), four);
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
}

#[test]
fn no_double_charge() {
    let mut dice = Dice(1_392);
    let mut dearer = 0;
    for _ in 0..10_000 {
        let mut owed: Standards = std::array::from_fn(|_| dice.below(2_000) as u16);
        owed.sort_unstable();
        let mut price = || dice.below(50_000) as i32;
        let prices = Prices {
            d3: price(),
            d4: price(),
            d5: price(),
            d6: price(),
            d7: None,
            waiver: None,
        };
        let found = cheapest(owed, prices).unwrap();
        let each = [prices.d3, prices.d4, prices.d5, prices.d6].map(i64::from);
        let four: i64 = each
            .into_iter()
            .zip(owed)
            .map(|(one, rins)| one * i64::from(rins))
            .sum();
        assert!(found.cost <= four, "{owed:?} {prices:?}");
        dearer += usize::from(found.cost < four);
        // Prices a hundred times as high cost a hundred times as much.
        let more = Prices {
            d3: prices.d3 * 100,
            d4: prices.d4 * 100,
            d5: prices.d5 * 100,
            d6: prices.d6 * 100,
            ..prices
        };
        assert_eq!(cheapest(owed, more).unwrap().cost, found.cost * 100);
    }
    assert!(dearer > 9_000, "{dearer}");
}

fn id(text: &str) -> RinLotId {
    RinLotId::parse(text).unwrap_or_else(|| panic!("{text}"))
}

#[test]
fn a_lot_has_one_name() {
    let lot = id("RIN-2026-D4-12");
    assert_eq!((lot.year, lot.code, lot.number), (2026, Code::D4, 12));
    assert_eq!(lot.to_string(), "RIN-2026-D4-12");
    for bad in [
        "",
        "2026-D4-1",
        "RIN-2026-D4",
        "RIN-2026-D4-1-1",
        "RIN-2026-D8-1",
        "RIN-2026-d4-1",
        "RIN-2026-D4-01",
        "RIN-26-D4-1",
        "RIN-+2026-D4-1",
        "RIN-2026-D4-4294967296",
    ] {
        assert_eq!(RinLotId::parse(bad), None, "{bad}");
    }
}

/// A million gallons in each of three years, by the law of each, as `tests/fixtures/bd_139_2/three_years.txt` has them too.
struct Three {
    book: RulePack,
    account: RfsAccount,
}

const D3: [bool; 4] = [true, false, true, true];
const D4: [bool; 4] = [false, true, true, true];
const D6: [bool; 4] = [false, false, false, true];

impl Three {
    fn new() -> Self {
        Self {
            book: pack().unwrap(),
            account: RfsAccount::starting(2025, NOTHING),
        }
    }

    fn open(&mut self) {
        let law = law(&self.book, self.account.year(), NOW).unwrap();
        self.account.open(&law, 1_000_000).unwrap();
    }

    /// Buy these RINs and use them.
    fn uses(&mut self, all: &[(&str, u64, [bool; 4])]) {
        for (lot, rins, toward) in all {
            let lot = id(lot);
            self.account.buy(lot, *rins).unwrap();
            let one = Retired {
                lot,
                rins: *rins,
                toward: *toward,
            };
            self.account.retire(&[one]).unwrap();
        }
    }

    /// 2025 is settled in full, and 31,001 of its RINs are left over.
    fn after_2025() -> Self {
        let mut three = Self::new();
        three.open();
        three.uses(&[
            ("RIN-2025-D3-1", 7_100, D3),
            ("RIN-2025-D4-1", 36_000, D4),
            ("RIN-2025-D6-1", 88_200, D6),
        ]);
        three.account.buy(id("RIN-2025-D6-1"), 31_001).unwrap();
        assert_eq!(three.account.close().unwrap(), NOTHING);
        three
    }

    /// 2026 ends a hundred cellulosic RINs short, and everything else is served.
    fn after_2026() -> Self {
        let mut three = Self::after_2025();
        three.open();
        let old = Retired {
            lot: id("RIN-2025-D6-1"),
            rins: 31_000,
            toward: D6,
        };
        three.account.retire(&[old]).unwrap();
        three.uses(&[
            ("RIN-2026-D3-1", 7_800, D3),
            ("RIN-2026-D4-1", 56_400, D4),
            ("RIN-2026-D6-1", 59_800, D6),
        ]);
        assert_eq!(three.account.close().unwrap(), [100 * PARTS, 0, 0, 0]);
        three
    }
}

/// The refused step, its registered refusal, and that nothing changed.
fn refused(account: &RfsAccount, why: Result<(), Refused>, after: &RfsAccount) -> Refusal {
    let why = why.unwrap_err();
    assert_eq!((&*why.state, account), (account, after));
    let refusal = Refusal::try_from(&why).unwrap();
    // The account stands in it: what it holds, and what it owes.
    let state = account.to_string();
    assert!(refusal.what().ends_with(&state), "{}", refusal.what());
    refusal
}

#[test]
fn a_fifth_of_last_year_s_rins_and_not_one_more() {
    let mut three = Three::after_2025();
    three.open();
    let old = |rins| Retired {
        lot: id("RIN-2025-D6-1"),
        rins,
        toward: D6,
    };
    let before = three.account.clone();
    let why = three.account.retire(&[old(31_001)]);
    let refusal = refused(&before, why, &three.account);
    let wanted = (704, "hard_requirement_breach", 7, "narrow_domain");
    assert_eq!(said(&refusal), wanted);
    assert!(refusal.what().contains("RIN-2025-D6-1 31001"));
    // A fifth, in two parts. Then one more is refused as well.
    three.account.retire(&[old(1), old(30_999)]).unwrap();
    let before = three.account.clone();
    let why = three.account.retire(&[old(1)]);
    refused(&before, why, &three.account);
    assert_eq!(three.account.lots()[&id("RIN-2025-D6-1")], 1);
}

/// Nobody uses up a RIN for nothing, by a word that was left out.
#[test]
fn a_rin_that_serves_nothing_is_not_used() {
    let mut three = Three::after_2025();
    three.open();
    let before = three.account.clone();
    let one = Retired {
        lot: id("RIN-2025-D6-1"),
        rins: 1,
        toward: [false; 4],
    };
    let why = three.account.retire(&[one]);
    assert_eq!(why.as_ref().unwrap_err().breach, Breach::Idle(one.lot));
    let refusal = refused(&before, why, &three.account);
    let wanted = (704, "hard_requirement_breach", 7, "narrow_domain");
    assert_eq!(said(&refusal), wanted);
}

/// What was carried in is a part of what the year owes, so a fifth is taken of both together (80.1407(a), 80.1427(a)(5)). Whoever carries a deficit in one category may be
/// short in another.
#[test]
fn a_deficit_counts_in_its_own_category_only() {
    let mut three = Three::after_2026();
    three.open();
    three.account.buy(id("RIN-2026-D3-2"), 1_701).unwrap();
    let old = |rins| Retired {
        lot: id("RIN-2026-D3-2"),
        rins,
        toward: D3,
    };
    // A fifth of the year's own 8,400 would be 1,680.
    three.account.retire(&[old(1_700)]).unwrap();
    let why = three.account.clone().retire(&[old(1)]).unwrap_err();
    assert_eq!(why.breach, Breach::TooManyOld(0));
    three.uses(&[
        ("RIN-2027-D3-1", 6_800, D3),
        ("RIN-2027-D4-1", 53_600, D4),
        ("RIN-2027-D5-1", 4_000, [false, false, true, true]),
        ("RIN-2027-D6-1", 91_700, D6),
    ]);
    let short = [0, 100 * PARTS, 0, 0];
    assert_eq!(three.account.close().unwrap(), short);
}

/// The regulation rounds no obligation, so a piece of a RIN is owed as well, and one more whole RIN pays it.
#[test]
fn a_piece_of_a_rin_is_owed_too() {
    let mut three = Three::after_2025();
    let law = law(&three.book, 2026, NOW).unwrap();
    three.account.open(&law, 1_000_001).unwrap();
    assert_eq!(three.account.owing()[0], 7_900 * PARTS + 79);
    three.uses(&[("RIN-2026-D3-1", 7_900, D3)]);
    assert_eq!(three.account.owing()[0], 79);
    three.uses(&[("RIN-2026-D3-2", 1, D3)]);
    assert_eq!(three.account.owing()[0], 0);
}

#[test]
fn vintage_y_plus_2_704() {
    let mut three = Three::after_2026();
    three.open();
    let before = three.account.clone();
    let one = Retired {
        lot: id("RIN-2025-D6-1"),
        rins: 1,
        toward: D6,
    };
    let why = three.account.retire(&[one]);
    let refusal = refused(&before, why, &three.account);
    let wanted = (704, "credit_vintage_ineligible", 7, "supply_input");
    assert_eq!(said(&refusal), wanted);
}

#[test]
fn deficit_carry_settled_next_year() {
    let mut three = Three::after_2026();
    assert_eq!(three.account.carried(), [100 * PARTS, 0, 0, 0]);
    three.open();
    // 8,400 cellulosic RINs of its own, and the hundred. Nothing else is owed twice.
    let owes = [8_500, 53_700, 66_100, 157_800].map(|rins| rins * PARTS);
    assert_eq!(three.account.owing(), owes);
    three.uses(&[
        ("RIN-2027-D3-1", 8_450, D3),
        ("RIN-2027-D4-1", 57_650, D4),
        ("RIN-2027-D6-1", 91_700, D6),
    ]);
    // Part of it is paid, and what is left is left in that category.
    assert_eq!(three.account.owing(), [50 * PARTS, 0, 0, 0]);
    let before = three.account.clone();
    let why = three.account.close().map(|_| ());
    let refusal = refused(&before, why, &three.account);
    let wanted = (704, "deficit_carry_prohibited", 7, "supply_input");
    assert_eq!(said(&refusal), wanted);
    assert!(refusal.what().contains("owes cellulosic 50.0000"));
    // One is missing still, and then none.
    three.uses(&[("RIN-2027-D3-1", 49, D3)]);
    let why = three.account.close().unwrap_err();
    assert_eq!(why.breach, Breach::DeficitAgain(0));
    three.uses(&[("RIN-2027-D3-1", 1, D3)]);
    assert_eq!(three.account.close().unwrap(), NOTHING);
    assert_eq!(three.account.year(), 2028);
}

#[test]
fn d7_double_assignment_refused() {
    let owes_both = Law {
        year: 2026,
        standards: [10_000, 10_000, 20_000, 20_000],
        sources: Vec::new(),
    };
    let start = |sevens| {
        let mut account = RfsAccount::starting(2026, NOTHING);
        account.buy(id("RIN-2026-D7-1"), sevens).unwrap();
        account.buy(id("RIN-2026-D5-1"), 1).unwrap();
        account.open(&owes_both, 1).unwrap();
        account
    };
    let seven = |toward| Retired {
        lot: id("RIN-2026-D7-1"),
        rins: 1,
        toward,
    };
    // One of cellulosic diesel and one other advanced RIN are two, and still cannot serve both.
    let mut account = start(1);
    let before = account.clone();
    let five = Retired {
        lot: id("RIN-2026-D5-1"),
        rins: 1,
        toward: Use::D5.serves(),
    };
    let why = account.retire(&[five, seven([true; 4])]);
    let refusal = refused(&before, why, &account);
    assert_eq!(said(&refusal).0, 704);
    let why = account.retire(&[five, seven(D3), seven(D4)]).unwrap_err();
    assert_eq!(why.breach, Breach::NotHeld(id("RIN-2026-D7-1")));
    // Two of them can, each its own way, and the account says which served what.
    let mut account = start(2);
    account.retire(&[seven(D3), seven(D4)]).unwrap();
    assert_eq!(account.close().unwrap(), NOTHING);
    let served: Vec<_> = account.retired().iter().map(|one| one.1.toward).collect();
    assert_eq!(served, [D3, D4]);
}

#[test]
fn a_year_is_opened_and_closed_once_and_in_order() {
    let book = pack().unwrap();
    let of = |year| law(&book, year, NOW).unwrap();
    let mut account = RfsAccount::starting(2026, NOTHING);
    let order = |why: Refused, year| assert_eq!(why.breach, Breach::Order(year));
    order(account.close().unwrap_err(), 2026);
    order(account.retire(&[]).unwrap_err(), 2026);
    order(account.open(&of(2025), 1).unwrap_err(), 2026);
    order(account.open(&of(2027), 1).unwrap_err(), 2026);
    account.open(&of(2026), 0).unwrap();
    order(account.open(&of(2026), 1).unwrap_err(), 2026);
    account.close().unwrap();
    order(account.open(&of(2026), 1).unwrap_err(), 2027);
    let lot = id("RIN-2027-D6-1");
    account.buy(lot, u64::MAX).unwrap();
    let why = account.buy(lot, 1).unwrap_err();
    assert_eq!(why.breach, Breach::Uncounted(lot));
    let refusal = Refusal::try_from(&why).unwrap();
    assert_eq!(said(&refusal).0, 704);
}

#[test]
fn incidence_pi_1_and_pi_0() {
    // A barrel at $80 before anybody's RINs, and a cost that goes up from $12 by $1.
    let base = ProductPrice {
        usd: usd(8_000),
        basis: IncidenceBasis::Base,
    };
    let left = |share: i128, cost: i128| {
        let home = base.with_cost(usd(share), usd(cost)).unwrap();
        home.after_rins(usd(cost)).unwrap()
    };
    // Buyers bear all of it: nothing changes for the refiner. They bear none: it is a dollar less. They bear 60 percent: 40 cents less.
    assert_eq!(
        (left(100, 1_200), left(100, 1_300)),
        (usd(8_000), usd(8_000))
    );
    assert_eq!((left(0, 1_200), left(0, 1_300)), (usd(6_800), usd(6_700)));
    assert_eq!((left(60, 1_200), left(60, 1_300)), (usd(7_520), usd(7_480)));
    let home = base.with_cost(usd(100), usd(1_200)).unwrap();
    assert_eq!((home.usd, home.basis), (usd(9_200), IncidenceBasis::Gross));
}

#[test]
fn incidence_double_uplift_refused() {
    let paid = ProductPrice {
        usd: usd(9_200),
        basis: IncidenceBasis::Gross,
    };
    let twice = paid.with_cost(usd(100), usd(1_200)).unwrap_err();
    assert_eq!(twice, Incidence::Twice);
    let none = ProductPrice {
        basis: IncidenceBasis::Base,
        ..paid
    };
    let never = none.after_rins(usd(1_200)).unwrap_err();
    assert_eq!(never, Incidence::NotAdded);
    for why in [twice, never] {
        let refusal = why.refusal().unwrap().unwrap();
        let wanted = (803, "incidence_basis_conflict", 3, "fix_basis_map");
        assert_eq!(said(&refusal), wanted);
    }
    // A number too large for the fraction is no conflict of two bases.
    let huge = ProductPrice {
        usd: Rational::from_int(i128::MAX),
        ..none
    };
    let why = huge.with_cost(usd(100), usd(100)).unwrap_err();
    assert!(matches!(why, Incidence::Size(_)));
    assert_eq!(why.refusal(), Ok(None));
    // A share of 60 was meant as 60 percent, and a cost below nothing is none.
    for (share, cost) in [(6_000, 1_200), (-1, 1_200), (101, 1_200), (60, -1)] {
        let why = none.with_cost(usd(share), usd(cost)).unwrap_err();
        assert_eq!((&why, why.refusal()), (&Incidence::Outside, Ok(None)));
    }
}

#[test]
fn the_day_before_the_rule_nobody_knew_the_cut() {
    // Who settled 2025 by what was known in December 2025 owed 0.81 percent.
    let book = pack().unwrap();
    let then = law(&book, 2025, day(2025, 12, 31)).unwrap();
    assert_eq!(then.standards[0], 81);
    let cut: Vec<_> = book.restatements(NOW);
    let ids: Vec<_> = cut.iter().map(|one| one.edition.id.as_str()).collect();
    // The four numbers of 2026 came on its first of April, for the days since New Year, and the cut for a year that was over.
    assert_eq!(ids.len(), 5);
    let cut = &cut[0];
    assert_eq!(cut.edition.id, "RED-RFS-US-20260615-1");
    assert_eq!((cut.from, cut.until), (day(2025, 1, 1), day(2026, 1, 1)));
}
