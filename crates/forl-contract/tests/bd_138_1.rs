//! BD-138.1: contracts as data, their prices in exact fractions, and what it is worth to choose. The contracts are made up; they stand in `fixtures/bd_138/`.

use forl_contract::*;
use forl_qty::{Rational, RoundingMode, RoundingPoint, RoundingRule};
use forl_types::{CivilDate, ContractId, FactorId, JsonValue, KeyToken, PartyId};
use std::collections::BTreeSet;
use std::num::NonZeroU128;

const ALL: &str = include_str!("fixtures/bd_138/contracts.json");
const OFFERS: &str = include_str!("fixtures/bd_138/offers.json");

fn all() -> Vec<(String, JsonValue)> {
    let JsonValue::Object(all) = JsonValue::parse(ALL).unwrap() else {
        panic!("no object");
    };
    all
}

fn json(name: &str) -> JsonValue {
    all().into_iter().find(|(one, _)| one == name).unwrap().1
}

fn contract(name: &str) -> Contract {
    Contract::from_json(&json(name)).unwrap()
}

/// The place in the file that `path` names, `legs.0.price` for one.
fn at<'a>(json: &'a mut JsonValue, path: &str) -> &'a mut JsonValue {
    path.split('.').fold(json, |json, k| match json {
        JsonValue::Array(items) => &mut items[k.parse::<usize>().unwrap()],
        JsonValue::Object(fields) => {
            let field = fields.iter_mut().find(|(name, _)| name == k);
            &mut field.unwrap_or_else(|| panic!("no {k} in {path}")).1
        }
        _ => panic!("{path} leads nowhere"),
    })
}

fn set(json: &mut JsonValue, path: &str, k: &str, value: &str) {
    let object = if path.is_empty() {
        json
    } else {
        at(json, path)
    };
    let JsonValue::Object(fields) = object else {
        panic!("{path} is no object");
    };
    fields.retain(|(name, _)| name != k);
    fields.push((k.to_owned(), JsonValue::parse(value).unwrap()));
}

fn without(json: &mut JsonValue, path: &str, k: &str) {
    let object = if path.is_empty() {
        json
    } else {
        at(json, path)
    };
    let JsonValue::Object(fields) = object else {
        panic!("{path} is no object");
    };
    let before = fields.len();
    fields.retain(|(name, _)| name != k);
    assert_eq!(fields.len() + 1, before, "{path} had no {k}");
}

/// The code, the subcase and the fix that a file is refused with, and the field.
fn refused(json: &JsonValue) -> (u16, Option<&'static str>, String) {
    let error = Contract::from_json(json).unwrap_err();
    let (ContractError::Missing { field, .. } | ContractError::NotOfItsFamily { field, .. }) =
        &error
    else {
        panic!("no refusal of its own: {error}");
    };
    let refusal = error.refusal().unwrap().unwrap();
    assert_eq!(refusal.exit().value(), 3);
    assert_eq!(refusal.raised_by(), "forl-contract");
    assert_eq!(refusal.fix().key(), "supply_input");
    (refusal.code().value(), refusal.subcase(), field.clone())
}

#[test]
fn ids_are_strict() {
    fn check<T: std::str::FromStr + std::fmt::Display>(good: &[&str], bad: &[&str]) {
        for text in good {
            assert_eq!(text.parse::<T>().ok().unwrap().to_string(), *text);
        }
        for text in bad {
            assert!(text.parse::<T>().is_err(), "{text} is no id");
        }
    }
    check::<ContractId>(
        &["CTR-gulf-0001", "CTR-a.b-1"],
        &[
            "CTR-gulf",
            "CTR--1",
            "CTR-gulf-1x",
            "ctr-gulf-1",
            "CTR- -1",
            " CTR-gulf-1",
        ],
    );
    check::<PartyId>(
        &["PTY-000001"],
        &["PTY-1", "PTY-0000001", "PTY-00000a", "000001"],
    );
    check::<FactorId>(&["dated-crude", "WTI:M1"], &["", "a b", "-a", "a/b"]);
    let one = ContractId::parse("CTR-gulf-0001").unwrap();
    assert_eq!(ContractId::decode(&one.encode()).unwrap(), one);
    assert!(PartyId::decode(&one.encode()).is_err());
}

fn unreadable(json: &JsonValue) -> String {
    let error = Contract::from_json(json).unwrap_err();
    assert!(
        matches!(error, ContractError::Unreadable(_)),
        "{error} has a code"
    );
    assert_eq!(error.refusal().unwrap(), None);
    error.to_string()
}

fn day(text: &str) -> CivilDate {
    text.parse().unwrap()
}

fn key(text: &str) -> KeyToken {
    text.parse().unwrap()
}

fn index(text: &str) -> FactorId {
    text.parse().unwrap()
}

fn usd(text: &str) -> Micro {
    Micro::parse(text).unwrap()
}

fn ratio(num: i128, den: u128) -> Rational {
    Rational::new(num, NonZeroU128::new(den).unwrap())
}

/// Weekends are closed, as 2027-03-26 is. The price is the day's number less that of 2027-02-28, over a hundred, on top of 80. Nothing is known after `last`.
fn board(last: &'static str) -> impl Fn(&FactorId, CivilDate) -> Option<Quote> {
    move |_, one| {
        if one > day(last) {
            return None;
        }
        // 1970-01-01 was a Thursday.
        let weekend = matches!((one.day_number() + 3).rem_euclid(7), 5 | 6);
        if weekend || one == day("2027-03-26") {
            return Some(Quote::Closed);
        }
        let n = one.day_number() - day("2027-02-28").day_number();
        Some(Quote::At(Micro(80_000_000 + n * 10_000)))
    }
}

fn facts(happened: &[(Event, &str)]) -> Facts {
    Facts {
        happened: happened.iter().map(|(e, d)| (*e, day(d))).collect(),
        ..Facts::default()
    }
}

#[test]
fn rational_exact() {
    for (text, micro) in [
        ("71.25", 71_250_000),
        ("-1.25", -1_250_000),
        ("0.000001", 1),
        ("-0.5", -500_000),
        ("0", 0),
        ("1000000.5", 1_000_000_500_000),
    ] {
        assert_eq!(Micro::parse(text), Some(Micro(micro)));
        assert_eq!(Micro(micro).to_string(), text);
    }
    assert_eq!(Micro(i64::MIN).to_string(), "-9223372036854.775808");
    for text in [
        "",
        "-",
        ".5",
        "1e3",
        "1.2345678",
        "+1",
        "1,5",
        "--1",
        "9223372036855",
    ] {
        assert_eq!(Micro::parse(text), None, "{text}");
    }
    // A third of a cent stays one: 71.25, 71.26 and 71.28 have the mean 71.26333...
    let quotes = [
        ("2027-03-01", "71.25"),
        ("2027-03-02", "71.26"),
        ("2027-03-03", "71.28"),
    ];
    let quotes = quotes.map(|(d, u)| (day(d), usd(u)));
    let board = |_: &FactorId, one: CivilDate| {
        let quote = quotes.iter().find(|(d, _)| *d == one);
        Some(quote.map_or(Quote::Closed, |(_, u)| Quote::At(*u)))
    };
    let window = Window::Month { later: 0 };
    let facts = facts(&[(Event::Delivery, "2027-03-17")]);
    let mean = window.average(&index("x"), &facts, &board).unwrap();
    assert_eq!(mean, ratio(21_379, 300));

    // No float anywhere in the crate.
    let src = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
    let mut files = 0;
    for file in std::fs::read_dir(src).unwrap() {
        let file = file.unwrap().path();
        let text = std::fs::read_to_string(&file).unwrap();
        for word in ["f32", "f64", "as_f", "from_f", "det::"] {
            assert!(!text.contains(word), "{word} in {}", file.display());
        }
        files += 1;
    }
    assert_eq!(files, 7);
}

/// The fields that a contract can do without. Everything else in the fixtures is needed, and its absence is 821 by its own name.
const OPTIONAL: [&str; 4] = ["incoterm", "options", "escalators", "margin"];

/// Every field of every object in a file, each with the place of its object.
fn objects(json: &JsonValue, path: &str, into: &mut Vec<(String, String)>) {
    let below = |k: &str| match path {
        "" => k.to_owned(),
        path => format!("{path}.{k}"),
    };
    match json {
        JsonValue::Object(fields) => {
            for (k, value) in fields {
                into.push((path.to_owned(), k.clone()));
                objects(value, &below(k), into);
            }
        }
        JsonValue::Array(items) => {
            for (n, item) in items.iter().enumerate() {
                objects(item, &below(&n.to_string()), into);
            }
        }
        _ => {}
    }
}

#[test]
fn incomplete_contract_821() {
    let mut tried = 0;
    for (name, whole) in all() {
        let mut places = Vec::new();
        objects(&whole, "", &mut places);
        for (path, field) in places {
            let mut less = whole.clone();
            without(&mut less, &path, &field);
            // Who buys by the term has to have a say in how much.
            let options = (name.as_str(), field.as_str()) == ("term_supply", "options");
            let wanted = match field.as_str() {
                "options" if options => "volume_tolerance",
                optional if OPTIONAL.contains(&optional) => {
                    Contract::from_json(&less).unwrap();
                    continue;
                }
                // One word says where, and which it is stands in its name.
                "port" | "pipeline" | "tank" | "on_board_at" => "port, pipeline, tank or rack",
                "rack" if !path.ends_with("price") => "port, pipeline, tank or rack",
                "kept_by" => "with",
                "months_after_delivery" => "around",
                "day_of_next_month" => "days",
                needed => needed,
            };
            let refused = refused(&less);
            assert_eq!(refused, (821, None, wanted.into()), "{name} {path}");
            tried += 1;
        }
    }
    assert!(tried > 250, "only {tried} fields were taken away");
    // Neither what an option costs nor a second party may be left open, and a crack lies between two prices.
    let mut free = json("crude_offer");
    without(&mut free, "legs.0.options.0", "premium_usd_a_bbl");
    assert_eq!(refused(&free), (821, None, "premium_usd_a_bbl".into()));
    let mut alone = json("cash_swap");
    set(
        &mut alone,
        "",
        "parties",
        r#"[{"party":"PTY-000001","role":"refiner"}]"#,
    );
    assert_eq!(refused(&alone), (821, None, "parties[1]".into()));
    let mut crack = json("cash_swap");
    set(&mut crack, "", "instrument", r#""crack_swap""#);
    assert_eq!(refused(&crack), (821, None, "underlying[1]".into()));
    let mut line = json("letter_of_credit");
    set(&mut line, "", "against", "[]");
    assert_eq!(refused(&line), (821, None, "against[0]".into()));
}

#[test]
fn family_fixtures() {
    let kinds = [
        ("crude_offer", Kind::CrudeOffer, Family::Physical),
        ("term_supply", Kind::TermSupply, Family::Physical),
        ("product_sale", Kind::ProductSale, Family::Physical),
        ("nomination", Kind::Nomination, Family::Nomination),
        ("exchange", Kind::Exchange, Family::Exchange),
        (
            "supply_and_offtake",
            Kind::SupplyAndOfftake,
            Family::SupplyAndOfftake,
        ),
        ("crack_swap", Kind::Hedge, Family::Financial),
        ("cash_swap", Kind::Hedge, Family::Financial),
        ("option", Kind::Hedge, Family::Financial),
        ("credit_line", Kind::CreditLine, Family::Credit),
        ("letter_of_credit", Kind::LetterOfCredit, Family::Credit),
        ("guarantee", Kind::Guarantee, Family::Credit),
    ];
    assert_eq!(kinds.len(), all().len());
    for (name, kind, family) in kinds {
        let one = contract(name);
        assert_eq!(
            (one.terms.kind(), one.terms.kind().family()),
            (kind, family)
        );
    }
    // No family has a field that it does not need: no title on paper, no price in an exchange, no covenant in a letter of credit.
    let title = |name: &str| names(&json(name)).contains("title_transfer");
    assert!(title("product_sale") && title("exchange"));
    for name in ["cash_swap", "option", "letter_of_credit", "nomination"] {
        assert!(!title(name) && contract(name).terms.legs().is_empty());
    }
    let exchange = contract("exchange");
    assert_eq!(
        (exchange.terms.legs().len(), exchange.terms.priced().len()),
        (2, 0)
    );
    assert!(!names(&json("letter_of_credit")).contains("covenants"));
}

/// Every name of a field in it, however deep.
fn names(json: &JsonValue) -> BTreeSet<String> {
    match json {
        JsonValue::Object(fields) => {
            let inner = fields.iter().flat_map(|(k, v)| {
                let mut all = names(v);
                all.insert(k.clone());
                all
            });
            inner.collect()
        }
        JsonValue::Array(items) => items.iter().flat_map(names).collect(),
        _ => BTreeSet::new(),
    }
}

#[test]
fn family_field_inapplicable_821() {
    let inapplicable = Some("contract_family_field_inapplicable");
    for (name, path, field, value) in [
        ("cash_swap", "", "title_transfer", r#"{"with":"delivery"}"#),
        ("credit_line", "", "title_transfer", r#"{"with":"payment"}"#),
        ("option", "", "risk_of_loss", r#"{"port":"home-port"}"#),
        (
            "letter_of_credit",
            "",
            "covenants",
            r#"["fixed-charge-cover"]"#,
        ),
        ("letter_of_credit", "", "advance_rates", "[]"),
        (
            "cash_swap",
            "",
            "exercise",
            r#"{"right":"put","when":"any_day","premium_usd":1}"#,
        ),
        ("cash_swap", "", "legs", "[]"),
        ("cash_swap", "", "window", r#"{"months_after_delivery":0}"#),
        ("crude_offer", "", "channel", r#""rack_branded""#),
        ("crude_offer", "", "take_or_pay_bps", "9000"),
        ("crude_offer", "legs.0", "product", r#""ulsd""#),
        ("product_sale", "legs.0", "demurrage_usd_a_day", "45000"),
        (
            "product_sale",
            "legs.0.price",
            "window",
            r#"{"months_after_delivery":0}"#,
        ),
        ("product_sale", "legs.0.price", "index", r#""ulsd""#),
        (
            "exchange",
            "legs.1",
            "price",
            r#"{"formula":"fixed","usd":0}"#,
        ),
        ("exchange", "legs.0", "options", "[]"),
        ("nomination", "", "payment", "{}"),
    ] {
        let mut more = json(name);
        set(&mut more, path, field, value);
        assert_eq!(refused(&more), (821, inapplicable, field.into()), "{name}");
    }
    // A word that no family has is no field of another one.
    let mut typo = json("cash_swap");
    set(&mut typo, "", "titel_transfer", "1");
    assert!(unreadable(&typo).contains("titel_transfer"));
    for path in [
        "legs.0",
        "legs.0.price",
        "legs.0.delivery",
        "legs.0.quality",
        "legs.0.assay",
        "payment",
        "legs.0.price.window",
    ] {
        let mut typo = json("crude_offer");
        set(&mut typo, path, "colour", r#""red""#);
        assert!(unreadable(&typo).contains("colour"), "{path}");
    }
}

#[test]
fn cif_risk_on_loading() {
    let offer = contract("crude_offer");
    let leg = offer.terms.legs()[0].clone();
    assert_eq!(leg.incoterm.unwrap().code, IncotermCode::Cif);
    assert_eq!(leg.risk, Risk::OnBoard(key("far-port")));
    assert_eq!(leg.delivery, Place::Port(key("home-port")));
    let (seller, buyer) = (leg.from.clone(), leg.to.clone());
    let mut so_far = Vec::new();
    // Risk passes on board, and title only with the payment. A cargo that is lost at sea is the buyer's loss, and still the seller's oil.
    for (event, on, bears, owns) in [
        (Event::Nomination, "2027-03-02", &seller, &seller),
        (Event::Loading, "2027-03-10", &buyer, &seller),
        (Event::Discharge, "2027-03-28", &buyer, &seller),
        (Event::Payment, "2027-04-09", &buyer, &buyer),
    ] {
        so_far.push((event, on));
        let facts = facts(&so_far);
        assert_eq!(leg.bears_loss(&facts), bears, "{on}");
        assert_eq!(leg.holds_title(&facts), owns, "{on}");
    }
    // Under another title the same risk: the two have nothing to do with each other.
    let early = Leg {
        title: Title::With(Event::Loading),
        ..leg
    };
    let at_sea = facts(&so_far[..2]);
    assert_eq!(
        (early.bears_loss(&at_sea), early.holds_title(&at_sea)),
        (&buyer, &buyer)
    );

    // CIF with the risk at the port of discharge is a contradiction, and so is DAP with the risk on board.
    let mut wrong = json("crude_offer");
    set(
        &mut wrong,
        "legs.0",
        "risk_of_loss",
        r#"{"port":"home-port"}"#,
    );
    assert!(unreadable(&wrong).contains("CIF"));
    let mut aboard = json("crude_offer");
    set(&mut aboard, "legs.0.incoterm", "code", r#""DAP""#);
    assert!(unreadable(&aboard).contains("DAP"));
    let mut delivered = wrong.clone();
    set(
        &mut delivered,
        "legs.0",
        "incoterm",
        r#"{"code":"DAP","edition":2020}"#,
    );
    let delivered = Contract::from_json(&delivered).unwrap();
    assert_eq!(delivered.terms.legs()[0].bears_loss(&at_sea), &seller);
    // DAP is delivered at home, so the risk cannot pass in the port of shipment.
    let elsewhere = r#"{"port":"far-port"}"#;
    let mut early = json("crude_offer");
    set(&mut early, "legs.0", "risk_of_loss", elsewhere);
    set(&mut early, "legs.0.incoterm", "code", r#""DAP""#);
    assert!(unreadable(&early).contains("DAP"));
    // FAS: the risk passes beside the ship, before the journey. Whoever buys bears it from then on.
    set(&mut early, "legs.0.incoterm", "code", r#""FAS""#);
    let beside = Contract::from_json(&early).unwrap();
    let beside = beside.terms.legs()[0].clone();
    assert_eq!(beside.risk, Risk::At(Place::Port(key("far-port"))));
    let nominated = facts(&[(Event::Nomination, "2027-03-02")]);
    assert_eq!(beside.bears_loss(&nominated), &seller);
    assert_eq!(beside.bears_loss(&at_sea), &buyer);
    // Whoever wants an outturn risk can agree on it without an Incoterm.
    without(&mut wrong, "legs.0", "incoterm");
    Contract::from_json(&wrong).unwrap();
    // The oil in somebody else's contract stays theirs.
    let store = contract("supply_and_offtake");
    let inlet = store.terms.legs()[0].clone();
    let done = facts(&[
        (Event::Delivery, "2027-03-01"),
        (Event::Payment, "2027-03-05"),
    ]);
    assert_eq!(inlet.holds_title(&done).as_str(), "PTY-000201");
    assert_eq!(inlet.bears_loss(&done).as_str(), "PTY-000001");
}

/// FX-EDR-01 (§29.3): the window is expected at 100 and the reference at 90. The differential is -10 and the invoice 90. The registered fixture comes with BD-353.
#[test]
fn fx_edr_01_sign() {
    let parity = Parity {
        reference: Rational::from_int(90),
        window: Rational::from_int(100),
        negotiated: Micro(0),
        tolerance: Micro(0),
    };
    assert_eq!(parity.differential().unwrap(), Rational::from_int(-10));
    parity.check(usd("-10")).unwrap();
    // The old sign widens the gap, and is refused.
    let error = parity.check(usd("10")).unwrap_err();
    let wanted = Rational::from_int(-10);
    let stated = usd("10");
    assert_eq!(error, PriceError::OutOfParity { stated, wanted });

    // The whole equation, with an index that stands at 100 all month.
    let flat = |_: &FactorId, _: CivilDate| Some(Quote::At(usd("100")));
    let offer = |differential: Micro| Pricing::IndexAverage {
        index: index("flat"),
        window: Window::Month { later: 0 },
        differential,
        escalators: Vec::new(),
    };
    let facts = facts(&[(Event::Delivery, "2027-03-17")]);
    let price = |usd: Micro| offer(usd).price(&facts, &flat).unwrap();
    assert_eq!(price(usd("-10")).usd, Rational::from_int(90));
    assert_eq!(price(usd("10")).usd, Rational::from_int(110));
    // The honest control: a reference like the window needs nothing.
    let level = Parity {
        reference: parity.window,
        ..parity
    };
    assert_eq!(level.differential().unwrap(), Rational::from_int(0));
    // What was agreed on top comes on top, and the tolerance goes both ways.
    let agreed = Parity {
        negotiated: usd("0.75"),
        tolerance: usd("0.05"),
        ..parity
    };
    for (stated, fits) in [
        ("-9.25", true),
        ("-9.3", true),
        ("-9.2", true),
        ("-9.31", false),
        ("-9.19", false),
    ] {
        assert_eq!(agreed.check(usd(stated)).is_ok(), fits, "{stated}");
    }
}

/// The same in a contract with its own windows: the five quoted days after loading at 100, and the five before at 90. A differential by (29.2) brings the barrel to 90, and
/// its gravity and its option come on top.
#[test]
fn a_contract_is_priced_at_its_reference() {
    let sale = contract("crude_offer");
    let leg = sale.terms.priced()[0].clone();
    let Pricing::IndexAverage { index, window, .. } = &leg.price else {
        panic!("{:?}", leg.price);
    };
    let mut facts = facts(&[(Event::Loading, "2027-03-10")]);
    facts.measured.insert(key("api"), usd("33.9"));
    let board = |_: &FactorId, on: CivilDate| {
        let after = on > day("2027-03-10");
        Some(Quote::At(usd(if after { "100" } else { "90" })))
    };
    let before = Window::Days {
        around: Event::Loading,
        first: -5,
        last: -1,
        quoted: true,
    };
    let parity = Parity {
        reference: before.average(index, &facts, &board).unwrap(),
        window: window.average(index, &facts, &board).unwrap(),
        negotiated: Micro(0),
        tolerance: Micro(0),
    };
    assert_eq!(parity.differential().unwrap(), Rational::from_int(-10));
    let rule = RoundingRule {
        mode: RoundingMode::HalfEven,
        granularity_minor: 1,
        at: RoundingPoint::Invoice,
    };
    // 90 + 3 steps of 0.03 + 0.05 for the option, for a thousand barrels.
    for (stated, fits, cents) in [("-10", true, 9_014_000), ("10", false, 11_014_000)] {
        assert_eq!(parity.check(usd(stated)).is_ok(), fits);
        let mut leg = leg.clone();
        if let Pricing::IndexAverage { differential, .. } = &mut leg.price {
            *differential = usd(stated);
        }
        let invoice = leg.invoice(usd("1000"), &facts, &board, rule).unwrap();
        assert_eq!(invoice.usd.minor, cents, "{stated}");
    }
}

/// The value of a choice between the windows of a contract, from the prices that the contract itself gives in each world.
#[test]
fn a_choice_of_windows_is_worth_what_the_contract_pays() {
    let sale = contract("crude_offer");
    let mut leg = sale.terms.priced()[0].clone();
    let mut facts = facts(&[(Event::Loading, "2027-03-10")]);
    facts.measured.insert(key("api"), usd("33.6"));
    // Without an option over windows there is one price.
    let flat = |_: &FactorId, _: CivilDate| Some(Quote::At(usd("100")));
    let price = |leg: &Priced, board: &Board<'_>| leg.by_window(&facts, board).unwrap();
    assert_eq!(price(&leg, &flat), [ratio(9875, 100)]);

    let days = |first, last| Window::Days {
        around: Event::Loading,
        first,
        last,
        quoted: true,
    };
    leg.options = vec![EmbeddedOption {
        holder_buys: true,
        premium: usd("4"),
        right: Right::Window(vec![days(6, 10)]),
    }];
    // The index stands at the first number for five days after loading, and then at the second.
    let worlds = [["90", "110"], ["98", "101"], ["104", "99"], ["108", "97"]];
    let prices = worlds.map(|[early, late]| {
        let board = |_: &FactorId, on: CivilDate| {
            let first = on <= day("2027-03-15");
            Some(Quote::At(usd(if first { early } else { late })))
        };
        let both = price(&leg, &board);
        let micro = both.iter().map(|usd| {
            let whole = usd.checked_mul(Rational::from_int(1_000_000)).unwrap();
            assert_eq!(whole.den().get(), 1);
            i64::try_from(whole.num()).unwrap()
        });
        <[i64; 2]>::try_from(micro.collect::<Vec<_>>()).unwrap()
    });
    let seen = worth(true, (0..).zip(prices)).unwrap();
    // The windows are at 100 on average and the lower ones at 96. The differential is -1.25.
    assert_eq!(
        (seen.bound, seen.free),
        (ratio(9875, 100), ratio(9475, 100))
    );
    leg.options[0].paid(&seen, Micro(0)).unwrap();
    leg.options[0].premium = usd("3.99");
    let error = leg.options[0].paid(&seen, Micro(0)).unwrap_err();
    let short_usd = ratio(1, 100);
    assert_eq!(error, PriceError::FreeOption { short_usd });
}

/// Pairs of window averages around 100 with a deviation of 5, in millionths of a dollar. Each pair comes with its mirror image, so both means are 100 exactly.
fn two_windows(draws: u64) -> impl Iterator<Item = [i64; 2]> {
    // SplitMix64 (Steele, Lea, Flood 2014), and the polar form of Box and Muller.
    let mut state = 0x0138_0001_u64;
    let mut uniform = move || {
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1_u64 << 53) as f64
    };
    (0..draws / 2).flat_map(move |_| {
        let (a, b) = loop {
            let (a, b) = (2.0 * uniform() - 1.0, 2.0 * uniform() - 1.0);
            let s = a * a + b * b;
            if s > 0.0 && s < 1.0 {
                let r = (-2.0 * s.ln() / s).sqrt();
                break (a * r, b * r);
            }
        };
        let up = [a, b].map(|z| (5e6 * z).round() as i64);
        [up.map(|d| 100_000_000 + d), up.map(|d| 100_000_000 - d)]
    })
}

fn float(r: Rational) -> f64 {
    r.num() as f64 / r.den().get() as f64
}

fn chooser(premium: &str) -> EmbeddedOption {
    let days = |first, last| Window::Days {
        around: Event::Loading,
        first,
        last,
        quoted: true,
    };
    EmbeddedOption {
        holder_buys: true,
        premium: usd(premium),
        right: Right::Window(vec![days(1, 5), days(6, 10)]),
    }
}

const DRAWS: u64 = 2_000_000;

/// The lower of two averages, seen before the choice: 100 - 5/√π = 97.179, which is worth 2.821 $/bbl.
#[test]
fn free_option_2_82() {
    let after = worth(true, (0..).zip(two_windows(DRAWS))).unwrap();
    assert_eq!(after.bound, Rational::from_int(100));
    let exact = 100.0 - 5.0 / std::f64::consts::PI.sqrt();
    // The deviation of the lower one is 4.13, so that of the mean of a million independent pairs is about 0.003.
    assert!(
        (float(after.free) - exact).abs() < 0.012,
        "{}",
        float(after.free)
    );
    assert!((float(after.worth) - 2.8209).abs() < 0.012);
    // Equal averages do not make it free. Its holder pays for it, or it is refused.
    let tolerance = usd("0.02");
    for premium in ["0", "1", "2.78"] {
        let error = chooser(premium).paid(&after, tolerance).unwrap_err();
        assert!(matches!(error, PriceError::FreeOption { .. }), "{premium}");
    }
    chooser("2.82").paid(&after, tolerance).unwrap();
    // A seller who chooses takes the higher one, and gains as much.
    let seller = worth(false, (0..).zip(two_windows(DRAWS))).unwrap();
    assert!((float(seller.free) - (200.0 - exact)).abs() < 0.012);
    assert!(seller.worth.num() > 0);
}

/// The same two windows, and a holder who chooses before either has been seen: 100, and worth nothing at all.
#[test]
fn free_option_pre_observation_control() {
    let before = worth(true, two_windows(DRAWS).map(|usd| (0, usd))).unwrap();
    assert_eq!(before.free, Rational::from_int(100));
    assert_eq!(before.worth, Rational::from_int(0));
    chooser("0").paid(&before, Micro(0)).unwrap();
    // Who has seen something, but not all, stands between the two. Here they know in which of 4 classes each world lies.
    let worlds =
        [[90, 110], [98, 101], [104, 99], [108, 97]].map(|w| w.map(|usd: i64| usd * 1_000_000));
    let value = |knows: [u64; 4]| worth(true, knows.into_iter().zip(worlds)).unwrap();
    let (none, half, all) = (value([0; 4]), value([0, 0, 1, 1]), value([0, 1, 2, 3]));
    assert_eq!(
        (none.bound, none.free),
        (Rational::from_int(100), Rational::from_int(100))
    );
    // Half: (90 + 98 + 99 + 97) / 4 = 96, which is also what they take who have seen all.
    assert_eq!(
        (half.free, all.free),
        (Rational::from_int(96), Rational::from_int(96))
    );
    let mixed = value([0, 1, 1, 2]);
    // The middle two look alike: 98 + 104 = 202 against 101 + 99 = 200.
    assert_eq!(mixed.free, ratio(90 + 200 + 97, 4));
    // Out of order one number could mean two choices.
    assert!(matches!(
        worth(true, [(1, [1, 2]), (0, [1, 2])]),
        Err(PriceError::Worlds(_))
    ));
    assert!(matches!(worth::<2>(true, []), Err(PriceError::Worlds(_))));
}

#[test]
fn fixed_price_no_window() {
    let sale = contract("product_sale");
    let one = sale.terms.priced()[0].clone();
    // Nobody is asked for a quote.
    let nobody =
        |_: &FactorId, _: CivilDate| -> Option<Quote> { panic!("a fixed price asked for one") };
    let price = one.price(&Facts::default(), &nobody).unwrap();
    assert_eq!(price.lines, [("fixed".to_owned(), ratio(483, 5))]);
    let rule = RoundingRule {
        mode: RoundingMode::HalfEven,
        granularity_minor: 1,
        at: RoundingPoint::Invoice,
    };
    let invoice = one
        .invoice(usd("195.238"), &Facts::default(), &nobody, rule)
        .unwrap();
    // 195.238 bbl at 96.60 are 18,859.9908 dollars.
    assert_eq!(invoice.usd.minor, 1_885_999);
    assert_eq!(invoice.rounding.residual(), ratio(8, 100));
    assert_eq!(invoice.usd.ccy.as_str(), "USD");
    // An indexed price needs one, and says so.
    let mut open = json("crude_offer");
    without(&mut open, "legs.0.price", "window");
    assert_eq!(refused(&open), (821, None, "window".into()));
}

#[test]
fn exchange_two_legs_required() {
    let mut one = json("exchange");
    let JsonValue::Array(legs) = at(&mut one, "legs") else {
        panic!("no legs");
    };
    legs.truncate(1);
    assert_eq!(refused(&one), (821, None, "legs[1]".into()));
    let mut none = json("product_sale");
    set(&mut none, "", "legs", "[]");
    assert_eq!(refused(&none), (821, None, "legs[0]".into()));
    // Two deliveries in one direction are no exchange.
    let mut same = json("exchange");
    set(&mut same, "legs.1", "from", r#""PTY-000001""#);
    set(&mut same, "legs.1", "to", r#""PTY-000103""#);
    assert!(unreadable(&same).contains("nothing back"));
}

/// The list of assays that nobody may fit to is that of `registries/sources.toml`.
#[test]
fn asy04_reference_only() {
    let offer = contract("crude_offer");
    let sources: Vec<_> = offer.sources().into_iter().map(|s| s.as_str()).collect();
    assert_eq!(sources, ["SRC:ASY-04"]);
    assert!(!offer.may_be_fitted());
    assert!(contract("term_supply").may_be_fitted());
    assert!(contract("cash_swap").may_be_fitted());
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../registries/sources.toml");
    let text = std::fs::read_to_string(path).unwrap();
    let mut id = "";
    let mut only = Vec::new();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("id = ") {
            id = rest.trim_matches('"');
        }
        if line == r#"tier = "REF""# {
            only.push(id);
        }
    }
    assert_eq!(only, NEVER_FITTED);
}

#[test]
fn canonical_text_round_trip() {
    let mut digests = BTreeSet::new();
    for (name, json) in all() {
        let one = Contract::from_json(&json).unwrap();
        let text = one.to_json().render();
        assert_eq!(Contract::parse(&text).as_ref(), Ok(&one), "{name}");
        assert_eq!(Contract::parse(&text).unwrap().to_json().render(), text);
        assert!(
            digests.insert(one.digest()),
            "{name} has the digest of another"
        );
        // Nothing of the file is lost on the way.
        assert_eq!(names(&json), names(&one.to_json()), "{name}");
    }
    // The order of the fields says nothing, and another number says something.
    let mut turned = json("crude_offer");
    let JsonValue::Object(fields) = &mut turned else {
        panic!("no object");
    };
    fields.reverse();
    let offer = contract("crude_offer");
    assert_eq!(
        Contract::from_json(&turned).unwrap().digest(),
        offer.digest()
    );
    set(&mut turned, "legs.0.price", "differential", "-1.250001");
    assert_ne!(
        Contract::from_json(&turned).unwrap().digest(),
        offer.digest()
    );
    // The forms that no fixture has.
    let mut other = json("crude_offer");
    set(
        &mut other,
        "legs.0",
        "price",
        r#"{"formula":"netback","index":"ulsd","window":{"around":"notice_of_readiness","first_day":-2,"last_day":2,"counting":"all_days"},"deductions":[{"what":"freight","usd":3.1},{"what":"loss","usd":0.2}]}"#,
    );
    set(
        &mut other,
        "legs.0",
        "options",
        r#"[{"right":"window_choice","windows":[{"months_after_delivery":-1},{"months_after_delivery":1}],"holder":"seller","premium_usd_a_bbl":2.82},{"right":"last_look","quote_policy":"q-1","holder":"seller","premium_usd_a_bbl":0},{"right":"cancellation","fee_usd":250000,"holder":"buyer","premium_usd_a_bbl":0.1}]"#,
    );
    let other = Contract::from_json(&other).unwrap();
    assert_eq!(Contract::from_json(&other.to_json()).unwrap(), other);
    let mut tolling = json("product_sale");
    set(
        &mut tolling,
        "legs.0",
        "price",
        r#"{"formula":"tolling_fee","usd":4.5,"owner_of_feed":"PTY-000501"}"#,
    );
    let tolling = Contract::from_json(&tolling).unwrap();
    assert_eq!(Contract::from_json(&tolling.to_json()).unwrap(), tolling);
}

#[test]
fn windows_count_what_they_say() {
    let average = |window: Window, known: &'static str, happened: &[(Event, &str)]| {
        window.average(&index("x"), &facts(happened), &board(known))
    };
    let days = |first, last, quoted| Window::Days {
        around: Event::Loading,
        first,
        last,
        quoted,
    };
    // 2027-03-10 is a Wednesday. Five quoted days after it are the 11th, 12th, 15th, 16th and 17th, and five days are the 11th to the 15th without the weekend.
    let loaded = [(Event::Loading, "2027-03-10")];
    let price =
        |mean_of_days: i128, over: u128| ratio(80 * 100 * over as i128 + mean_of_days, 100 * over);
    assert_eq!(
        average(days(1, 5, true), "2027-03-31", &loaded),
        Ok(price(11 + 12 + 15 + 16 + 17, 5))
    );
    assert_eq!(
        average(days(1, 5, false), "2027-03-31", &loaded),
        Ok(price(11 + 12 + 15, 3))
    );
    assert_eq!(
        average(days(-2, 2, true), "2027-03-31", &loaded),
        Ok(price(8 + 9 + 10 + 11 + 12, 5))
    );
    assert_eq!(
        average(days(-5, -4, true), "2027-03-31", &loaded),
        Ok(price(3 + 4, 2))
    );
    assert_eq!(
        average(days(6, 7, true), "2027-03-31", &loaded),
        Ok(price(18 + 19, 2))
    );
    // On a closed day of loading day 0 has no quote, and the count goes on from there.
    let saturday = [(Event::Loading, "2027-03-13")];
    assert_eq!(
        average(days(0, 2, true), "2027-03-31", &saturday),
        Ok(price(15 + 16, 2))
    );
    // Good Friday is skipped like a weekend: after the 24th come the 25th and the 29th.
    let before_easter = [(Event::Loading, "2027-03-24")];
    assert_eq!(
        average(days(1, 2, true), "2027-03-31", &before_easter),
        Ok(price(25 + 29, 2))
    );
    // A month is all of it: March 2027 has 22 quoted days, and their numbers add up to 334.
    let delivered = [(Event::Delivery, "2027-03-17")];
    let quoted: Vec<i128> = (1..=31)
        .filter(|d| ![6, 7, 13, 14, 20, 21, 26, 27, 28].contains(d))
        .collect();
    assert_eq!((quoted.len(), quoted.iter().sum::<i128>()), (22, 334));
    assert_eq!(
        average(Window::Month { later: 0 }, "2027-03-31", &delivered),
        Ok(price(334, 22))
    );
    let from_december = [(Event::Delivery, "2026-12-31")];
    assert_eq!(
        average(Window::Month { later: 3 }, "2027-03-31", &from_december),
        average(Window::Month { later: 0 }, "2027-03-31", &delivered)
    );
    // What is not known yet has no average, and says which day is missing. What has not happened has none either.
    let (index, day) = (index("x"), day("2027-03-31"));
    assert_eq!(
        average(Window::Month { later: 0 }, "2027-03-30", &delivered),
        Err(PriceError::NoQuote { index, day })
    );
    assert_eq!(
        average(days(1, 5, true), "2027-03-31", &delivered),
        Err(PriceError::NotYet(Event::Loading))
    );
    let closed = |_: &FactorId, _: CivilDate| Some(Quote::Closed);
    for window in [days(1, 5, true), days(1, 5, false)] {
        let error = window
            .average(&self::index("x"), &facts(&loaded), &closed)
            .unwrap_err();
        assert!(matches!(error, PriceError::NeverQuoted { .. }));
    }
}

#[test]
fn the_whole_price() {
    let offer = contract("crude_offer");
    let one = offer.terms.priced()[0].clone();
    let mut facts = facts(&[(Event::Loading, "2027-03-10")]);
    let error = one.price(&facts, &board("2027-03-31")).unwrap_err();
    assert_eq!(error, PriceError::NotMeasured(key("api")));
    facts.measured.insert(key("api"), usd("33.35"));
    let price = one.price(&facts, &board("2027-03-31")).unwrap();
    // 80.142 less 1.25, less 2.5 steps of 0.03 for a crude below its reference, and 0.05 for the buyer's right to take more or less.
    let lines = [
        ("sea-crude", ratio(80_142, 1000)),
        ("differential", ratio(-5, 4)),
        ("api", ratio(-75, 1000)),
        ("volume_tolerance", ratio(5, 100)),
    ];
    assert_eq!(price.lines, lines.map(|(k, usd)| (k.to_owned(), usd)));
    assert_eq!(price.usd, ratio(78_867, 1000));
    // A seller's right makes it cheaper by as much.
    let mut sellers = one.clone();
    sellers.options[0].holder_buys = false;
    let less = sellers.price(&facts, &board("2027-03-31")).unwrap().usd;
    assert_eq!(less, ratio(78_767, 1000));

    let rule = RoundingRule {
        mode: RoundingMode::HalfEven,
        granularity_minor: 1,
        at: RoundingPoint::Invoice,
    };
    let invoice = one
        .invoice(usd("950123.456"), &facts, &board("2027-03-31"), rule)
        .unwrap();
    // 950,123.456 bbl at 78.867 are 74,933,386.604352 dollars.
    assert_eq!(invoice.usd.minor, 7_493_338_660);
    assert_eq!(invoice.rounding.residual(), ratio(4352, 10_000));

    // The rack: on a Sunday the posting of Friday holds. A price below nothing is one.
    let store = contract("supply_and_offtake");
    let outlet = store.terms.priced()[1].clone();
    let sunday = self::facts(&[(Event::Delivery, "2027-03-14")]);
    let price = outlet.price(&sunday, &board("2027-03-31")).unwrap();
    assert_eq!(price.usd, ratio(8012 - 250, 100));
    let below = Pricing::Netback {
        index: index("x"),
        window: Window::Month { later: 0 },
        deductions: vec![(key("freight"), usd("100"))],
    };
    let zero = |_: &FactorId, _: CivilDate| Some(Quote::At(usd("37.5")));
    assert_eq!(below.price(&sunday, &zero).unwrap().usd, ratio(-125, 2));
}

#[test]
fn offers_come_by_the_script() {
    let script = OfferScript::parse(OFFERS).unwrap();
    // Any function of what a draw is for will do; this one mixes it well enough.
    let draw = |what: Draw| {
        let n = match what {
            Draw::HowMany => 1,
            Draw::Day(n) => 1000 + u64::from(n),
            Draw::Premium(n) => 2000 + u64::from(n),
        };
        let z = n.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        let z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    };
    let march = script.month(2027, 3, draw).unwrap();
    assert!((20..=50).contains(&march.len()));
    assert!(march.is_sorted_by(|a, b| a.made <= b.made));
    let ids: BTreeSet<_> = march
        .iter()
        .map(|o| o.contract.id.as_str().to_owned())
        .collect();
    assert_eq!(ids.len(), march.len());
    assert!(ids.contains("CTR-script-202703001"));
    for offer in &march {
        assert!((day("2027-03-01")..=day("2027-03-31")).contains(&offer.made));
        assert_eq!(offer.until.day_number() - offer.made.day_number(), 3);
        assert!((-400_000..=600_000).contains(&offer.premium.0) && offer.premium.0 % 10_000 == 0);
        let days = (offer.contract.first_day, offer.contract.last_day);
        assert_eq!(days, (day("2027-04-01"), day("2027-04-30")));
        let Pricing::IndexAverage { differential, .. } = &offer.contract.terms.priced()[0].price
        else {
            panic!("another formula");
        };
        assert_eq!(differential.0, -1_250_000 + offer.premium.0);
        // An offer is a contract like any other.
        assert_eq!(
            Contract::from_json(&offer.contract.to_json()).as_ref(),
            Ok(&offer.contract)
        );
    }
    let premiums: BTreeSet<_> = march.iter().map(|o| o.premium).collect();
    assert!(premiums.len() > 10, "{} premiums", premiums.len());
    // The ends of the band, of the month and of the count are all reached, and nothing beyond them.
    let extreme = |bits: u64| {
        let one = script.month(2027, 3, |_| bits).unwrap();
        (one.len(), one[0].premium.to_string(), one[0].made)
    };
    assert_eq!(extreme(0), (20, "-0.4".into(), day("2027-03-01")));
    assert_eq!(extreme(u64::MAX), (50, "0.6".into(), day("2027-03-31")));
    // One offer more moves none of the others.
    let more = script.month(2027, 3, |what| {
        if what == Draw::HowMany {
            u64::MAX
        } else {
            draw(what)
        }
    });
    let more = more.unwrap();
    assert_eq!(more.len(), 50);
    assert!(march.iter().all(|offer| more.contains(offer)));

    for (k, value, why) in [
        ("premium_step", "0.03", "whole number of steps"),
        ("premium_step", "0", "whole number of steps"),
        ("premium_to", "-0.5", "whole number of steps"),
        ("offers_from", "51", "so many offers"),
        ("offers_to", "1000", "so many offers"),
        ("book", r#""two words""#, "no name"),
        ("colour", "1", "colour"),
    ] {
        let mut json = JsonValue::parse(OFFERS).unwrap();
        set(&mut json, "", k, value);
        let error = OfferScript::parse(&json.render()).unwrap_err().to_string();
        assert!(error.contains(why), "{k}: {error}");
    }
    for (name, why) in [
        ("cash_swap", "only crude and products"),
        ("term_supply", "only crude and products"),
    ] {
        let mut json = JsonValue::parse(OFFERS).unwrap();
        set(&mut json, "", "contract", &self::json(name).render());
        let error = OfferScript::parse(&json.render()).unwrap_err().to_string();
        assert!(error.contains(why), "{name}: {error}");
    }
}

/// §29.2, G-08: a plant on a pipeline owes for its crude long after it came, and one on the coast pays before the products are sold.
#[test]
fn days_of_payment() {
    let due = |name: &str, happened: &[(Event, &str)]| {
        let contract = contract(name);
        let (Terms::CrudeOffer(sale) | Terms::TermSupply(sale, _) | Terms::ProductSale(sale, _)) =
            &contract.terms
        else {
            panic!("{name} is no sale");
        };
        sale.payment.day(&facts(happened))
    };
    assert_eq!(
        due("term_supply", &[(Event::Delivery, "2027-03-16")]),
        Some(day("2027-04-20"))
    );
    assert_eq!(
        due("term_supply", &[(Event::Delivery, "2026-12-31")]),
        Some(day("2027-01-20"))
    );
    let at_sea = [
        (Event::Loading, "2027-03-10"),
        (Event::Discharge, "2027-04-14"),
    ];
    assert_eq!(due("crude_offer", &at_sea), Some(day("2027-04-09")));
    assert_eq!(
        due("product_sale", &[(Event::Invoice, "2027-03-31")]),
        Some(day("2027-04-10"))
    );
    assert_eq!(
        due("product_sale", &[(Event::Delivery, "2027-03-31")]),
        None
    );
}

/// §29.2, G-08, planted: both plants buy for 7.0 and sell for 7.9 million dollars. The one on a pipeline sells before it pays. The one on the coast pays when the ship sails.
#[test]
fn equal_margins_need_unequal_capital() {
    let crude = |trade, happened: &[(Event, &str)]| Payment::usual(trade).day(&facts(happened));
    let by_pipe = crude(Usual::PipelineCrude, &[(Event::Delivery, "2027-03-16")]);
    let documents = (Event::Documents, "2027-03-12");
    let by_sea = crude(Usual::Cargo, &[(Event::Loading, "2027-03-10"), documents]);
    assert_eq!(by_pipe, Some(day("2027-04-20")));
    assert_eq!(by_sea, Some(day("2027-03-12")));
    let plant = |pays: Option<CivilDate>, sells: &str| {
        let sold = Payment::usual(Usual::Products).day(&facts(&[(Event::Delivery, sells)]));
        [
            (pays.unwrap(), usd("-7000000")),
            (sold.unwrap(), usd("7900000")),
        ]
    };
    let (inland, coastal) = (plant(by_pipe, "2027-03-22"), plant(by_sea, "2027-04-18"));
    let margin = |flows: &[(CivilDate, Micro)]| -> i64 { flows.iter().map(|one| one.1.0).sum() };
    assert_eq!(margin(&inland), margin(&coastal));
    assert_eq!(laid_out(&inland), Some(usd("0")));
    assert_eq!(laid_out(&coastal), Some(usd("7000000")));
    // The products are paid within the plan's 2 to 12 days, and whoever buys a cargo needs a bank.
    let products = Payment::usual(Usual::Products);
    let Due::After { event, days } = products.due else {
        panic!("{products:?}");
    };
    assert_eq!((event, (2..=12).contains(&days)), (Event::Delivery, true));
    let bank = Payment::usual(Usual::Cargo).instrument;
    assert_eq!(bank, CreditInstrument::LetterOfCredit);
    // On one day what is paid goes first, whatever the order of the list, and only the worst day counts.
    let on = |date: &str, much: &str| (day(date), usd(much));
    let flows = [
        on("2027-03-03", "4"),
        on("2027-03-01", "-3"),
        on("2027-03-03", "-2"),
        on("2027-03-02", "1"),
    ];
    assert_eq!(laid_out(&flows), Some(usd("4")));
    assert_eq!(laid_out(&[]), Some(usd("0")));
    let most = (day("2027-03-01"), Micro(i64::MIN));
    assert_eq!(laid_out(&[most]), None);
}

#[test]
fn what_contradicts_itself_is_no_contract() {
    for (name, path, k, value, why) in [
        (
            "cash_swap",
            "",
            "format",
            r#""forl.contract.v2""#,
            "forl.contract.v1",
        ),
        ("cash_swap", "", "id", r#""CTR-1""#, "ContractId"),
        (
            "cash_swap",
            "",
            "last_day",
            r#""2027-02-28""#,
            "ends before",
        ),
        ("cash_swap", "", "fixed_usd", "9.54e1", "six places"),
        ("cash_swap", "", "fixed_usd", r#""95.4""#, "six places"),
        ("cash_swap", "", "amount", "-1", "below nothing"),
        ("cash_swap", "", "unit", r#""barrel""#, "unit"),
        ("cash_swap", "", "instrument", r#""straddle""#, "straddle"),
        (
            "product_sale",
            "legs.0",
            "to",
            r#""PTY-000001""#,
            "to itself",
        ),
        (
            "product_sale",
            "legs.0",
            "to",
            r#""PTY-000999""#,
            "no party",
        ),
        (
            "product_sale",
            "legs.0",
            "quantity",
            r#"{"from_bbl":2,"to_bbl":1,"measure":"net_60F"}"#,
            "no quantity",
        ),
        ("product_sale", "payment", "days", "401", "400"),
        (
            "crude_offer",
            "legs.0.price.window",
            "last_day",
            "0",
            "before it begins",
        ),
        (
            "crude_offer",
            "legs.0.price.window",
            "counting",
            r#""trading_days""#,
            "trading_days",
        ),
        (
            "crude_offer",
            "legs.0.price.escalators.0",
            "step",
            "0",
            "more than nothing",
        ),
        (
            "crude_offer",
            "legs.0.assay.properties.0",
            "p90",
            "33.1",
            "no distribution",
        ),
        (
            "crude_offer",
            "legs.0.assay.properties.0",
            "p50",
            "35",
            "no distribution",
        ),
        (
            "crude_offer",
            "legs.0",
            "incoterm",
            r#"{"code":"CIF","edition":2010}"#,
            "2020",
        ),
        (
            "letter_of_credit",
            "",
            "drawn_by",
            r#""PTY-000999""#,
            "no party",
        ),
        ("nomination", "", "carrier", r#""PTY-000999""#, "no party"),
        (
            "supply_and_offtake",
            "inlet.0",
            "title_transfer",
            r#"{"kept_by":"PTY-000999"}"#,
            "no party",
        ),
        (
            "supply_and_offtake",
            "",
            "repurchase",
            r#"{"formula":"fixed","usd":80}"#,
            "another day",
        ),
        (
            "supply_and_offtake",
            "",
            "repurchase",
            r#"{"formula":"index_average","index":"x","window":{"months_after_delivery":-12},"differential":0}"#,
            "another day",
        ),
        (
            "supply_and_offtake",
            "repurchase.window",
            "first_day",
            "-6",
            "another day",
        ),
        (
            "supply_and_offtake",
            "repurchase.window",
            "around",
            r#""loading""#,
            "another day",
        ),
        (
            "exchange",
            "",
            "differential",
            r#"{"formula":"tolling_fee","usd":1,"owner_of_feed":"PTY-000999"}"#,
            "no party",
        ),
        ("supply_and_offtake", "", "true_up_day", "29", "28"),
        (
            "supply_and_offtake",
            "outlet.0",
            "leg",
            r#""leg-1""#,
            "two legs",
        ),
    ] {
        let mut wrong = json(name);
        set(&mut wrong, path, k, value);
        let error = unreadable(&wrong);
        assert!(error.contains(why), "{name} {path} {k}: {error}");
    }
    let mut twice = json("cash_swap");
    set(
        &mut twice,
        "",
        "parties",
        r#"[{"party":"PTY-000001","role":"refiner"},{"party":"PTY-000001","role":"bank"}]"#,
    );
    assert!(unreadable(&twice).contains("twice"));
    assert!(matches!(
        Contract::parse("{"),
        Err(ContractError::Unreadable(_))
    ));
}
