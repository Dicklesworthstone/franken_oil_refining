//! `forl.contract.v1`: a contract as a file. What a family has to have and what it cannot have stands in one table each, and is looked at before anything else.

use crate::option::{EmbeddedOption, Right};
use crate::price::{Escalator, Micro, Pricing, Window};
use crate::terms::{
    Balance, Channel, Contract, Credit, CreditInstrument, Due, Event, Exercise, Hedge, Incoterm,
    IncotermCode, Inspector, Instrument, Kind, Leg, Material, Measure, Offtake, OptionRight,
    Payment, Place, Priced, Quality, Quantity, Risk, Role, Sale, Settlement, Shipment, Spread,
    Swap, Take, Terms, Title,
};
use forl_types::{
    CivilDate, FieldError, JsonFields as Fields, JsonValue, KeyToken, PartyId, Refusal,
    RegistryError,
};
use std::fmt;
use std::str::FromStr;

pub const FORMAT: &str = "forl.contract.v1";

/// Why a file is no contract.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ContractError {
    /// A term is missing without which nobody knows what was agreed.
    Missing { row: String, field: String },
    /// A term that another family has, and this one cannot have.
    NotOfItsFamily { row: String, field: String },
    /// Everything else: no JSON, a word that nobody knows, two terms that contradict each other.
    Unreadable(FieldError),
}

impl fmt::Display for ContractError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing { row, field } => write!(f, "{row}: has no `{field}`"),
            Self::NotOfItsFamily { row, field } => {
                write!(f, "{row}: has `{field}`, which it cannot have")
            }
            Self::Unreadable(why) => write!(f, "{why}"),
        }
    }
}

impl std::error::Error for ContractError {}

impl From<FieldError> for ContractError {
    fn from(why: FieldError) -> Self {
        match why.lacks {
            Some(field) => Self::Missing {
                row: why.row,
                field,
            },
            None => Self::Unreadable(why),
        }
    }
}

impl ContractError {
    /// 821. A file that cannot be read has no code of this crate's.
    pub fn refusal(&self) -> Result<Option<Refusal>, RegistryError> {
        let subcase = match self {
            Self::Missing { .. } => None,
            Self::NotOfItsFamily { .. } => Some("contract_family_field_inapplicable"),
            Self::Unreadable(_) => return Ok(None),
        };
        Refusal::new(821, subcase, "forl-contract", self.to_string()).map(Some)
    }
}

type R<T> = Result<T, ContractError>;

/// The fields that an object has to have, and those that it may have besides.
type Shape = (&'static [&'static str], &'static [&'static str]);

const HEAD: Shape = (
    &["format", "id", "kind", "parties", "first_day", "last_day"],
    &[],
);
const LEG: Shape = (
    &[
        "leg",
        "from",
        "to",
        "quantity",
        "quality",
        "delivery",
        "title_transfer",
        "risk_of_loss",
    ],
    &["incoterm"],
);
const PRICE: Shape = (&["price"], &["options"]);
const NOTHING: Shape = (&[], &[]);
const CRUDE: Shape = (&["grade", "origin", "assay"], &[]);
const PRODUCT: Shape = (&["product"], &[]);
const BY_SEA: Shape = (&["demurrage_usd_a_day"], &[]);
const AVERAGE: Shape = (&["index", "window", "differential"], &["escalators"]);
const NETBACK: Shape = (&["index", "window", "deductions"], &[]);
const RACK: Shape = (&["rack", "minus"], &[]);
const FIXED: Shape = (&["usd"], &[]);
const TOLLING: Shape = (&["usd", "owner_of_feed"], &[]);
const OPTION: Shape = (&["exercise"], &[]);

/// The fields of each kind besides those of [`HEAD`].
const fn shape(kind: Kind) -> Shape {
    match kind {
        Kind::CrudeOffer => (&["legs", "payment"], &[]),
        Kind::TermSupply => (
            &["legs", "payment", "take_or_pay_bps", "nominate_by_day"],
            &[],
        ),
        Kind::ProductSale => (&["legs", "payment", "channel"], &[]),
        Kind::Nomination => (&["carrier", "line", "monthly", "batch_cycle"], &[]),
        Kind::Exchange => (&["legs", "differential", "balance"], &[]),
        Kind::SupplyAndOfftake => (
            &[
                "inlet",
                "outlet",
                "true_up_day",
                "fee_usd_a_bbl",
                "repurchase",
            ],
            &[],
        ),
        Kind::Hedge => (
            &[
                "instrument",
                "underlying",
                "amount",
                "unit",
                "fixed_usd",
                "settlement",
            ],
            &["margin"],
        ),
        Kind::CreditLine => (&["limit_usd", "covenants", "advance_rates"], &[]),
        Kind::LetterOfCredit | Kind::Guarantee => (&["limit_usd", "drawn_by", "against"], &[]),
    }
}

/// Whether any family has a field of this name.
fn known(field: &str) -> bool {
    let kinds = Kind::WORDS.iter().map(|(_, kind)| shape(*kind));
    let others = [
        HEAD, LEG, PRICE, CRUDE, PRODUCT, BY_SEA, AVERAGE, NETBACK, RACK, FIXED, TOLLING, OPTION,
    ];
    let mut all = kinds.chain(others);
    all.any(|(need, may)| need.contains(&field) || may.contains(&field))
}

/// All that has to stand there does, and nothing that has no business there.
fn demand(o: &Fields<'_>, shapes: &[Shape]) -> R<()> {
    let row = || o.row().to_owned();
    let mut need = shapes.iter().flat_map(|(need, _)| *need);
    if let Some(field) = need.find(|field| o.peek(field).is_none()) {
        let field = (*field).to_owned();
        return Err(ContractError::Missing { row: row(), field });
    }
    let fits = |field: &&str| {
        let mut shapes = shapes.iter();
        shapes.any(|(need, may)| need.contains(field) || may.contains(field))
    };
    match o.names().into_iter().find(|field| !fits(field)) {
        Some(field) if known(field) => {
            let field = field.to_owned();
            Err(ContractError::NotOfItsFamily { row: row(), field })
        }
        // `finish` names it.
        _ => Ok(()),
    }
}

fn bad<T>(o: &Fields<'_>, what: impl Into<String>) -> R<T> {
    o.fail(what).map_err(ContractError::from)
}

fn missing<T>(o: &Fields<'_>, field: &str) -> R<T> {
    let (row, field) = (o.row().to_owned(), field.to_owned());
    Err(ContractError::Missing { row, field })
}

fn sub<'a>(o: &mut Fields<'a>, k: &str) -> R<Fields<'a>> {
    let row = format!("{} {k}", o.row());
    Ok(Fields::open(&row, o.need(k)?)?)
}

fn each<'a, T>(o: &mut Fields<'a>, k: &str, read: impl Fn(Fields<'a>) -> R<T>) -> R<Vec<T>> {
    let row = format!("{} {k}", o.row());
    let rows = o.list(k)?.iter().enumerate();
    rows.map(|(n, item)| read(Fields::open(&format!("{row}[{n}]"), item)?))
        .collect()
}

fn id<T: FromStr<Err: fmt::Display>>(o: &mut Fields<'_>, k: &str) -> R<T> {
    match o.text(k)?.parse() {
        Ok(id) => Ok(id),
        Err(why) => bad(o, format!("`{k}`: {why}")),
    }
}

/// A decimal number. An exponent is refused, because nobody writes a price with one.
fn micro(o: &mut Fields<'_>, k: &str) -> R<Micro> {
    let number = match o.need(k)? {
        JsonValue::Number(text) => Micro::parse(text),
        _ => None,
    };
    match number {
        Some(number) => Ok(number),
        None => bad(o, format!("`{k}` is no number with at most six places")),
    }
}

/// The same, and not below nothing.
fn amount(o: &mut Fields<'_>, k: &str) -> R<Micro> {
    match micro(o, k)? {
        number if number.0 >= 0 => Ok(number),
        number => bad(o, format!("`{k}` is {number}, which is below nothing")),
    }
}

/// A whole number in this range.
fn whole<T: TryFrom<i64>>(o: &mut Fields<'_>, k: &str, from: i64, to: i64) -> R<T> {
    let number = match o.need(k)? {
        JsonValue::Number(text) => text.parse::<i64>().ok(),
        _ => None,
    };
    let number = number.filter(|number| (from..=to).contains(number));
    match number.and_then(|number| T::try_from(number).ok()) {
        Some(number) => Ok(number),
        None => bad(o, format!("`{k}` is no whole number from {from} to {to}")),
    }
}

fn day(o: &mut Fields<'_>, k: &str) -> R<CivilDate> {
    id(o, k)
}

/// A list of names, each with a number.
fn numbers<T>(
    o: &mut Fields<'_>,
    k: &str,
    name: &str,
    read: impl Fn(&mut Fields<'_>) -> R<T>,
) -> R<Vec<(KeyToken, T)>> {
    each(o, k, |mut row| {
        let pair = (id(&mut row, name)?, read(&mut row)?);
        row.finish()?;
        Ok(pair)
    })
}

fn window(o: &mut Fields<'_>, k: &str) -> R<Window> {
    let mut o = sub(o, k)?;
    let window = if o.peek("months_after_delivery").is_some() {
        let later = whole(&mut o, "months_after_delivery", -12, 12)?;
        Window::Month { later }
    } else {
        let (first, last) = ("first_day", "last_day");
        let window = Window::Days {
            around: o.pick("around", Event::WORDS)?,
            first: whole(&mut o, first, -400, 400)?,
            last: whole(&mut o, last, -400, 400)?,
            quoted: o.pick("counting", &[("quoted_days", true), ("all_days", false)])?,
        };
        if matches!(window, Window::Days { first, last, .. } if first > last) {
            return bad(&o, "it ends before it begins");
        }
        window
    };
    o.finish()?;
    Ok(window)
}

fn pricing(o: &mut Fields<'_>, k: &str) -> R<Pricing> {
    let mut o = sub(o, k)?;
    if o.peek("formula").is_none() {
        return missing(&o, "formula");
    }
    let shapes = [
        ("index_average", AVERAGE),
        ("netback", NETBACK),
        ("rack_minus", RACK),
        ("fixed", FIXED),
        ("tolling_fee", TOLLING),
    ];
    let n = o.pick("formula", &[0, 1, 2, 3, 4].map(|n: usize| (shapes[n].0, n)))?;
    demand(&o, &[shapes[n].1])?;
    let price = match n {
        0 => Pricing::IndexAverage {
            index: id(&mut o, "index")?,
            window: window(&mut o, "window")?,
            differential: micro(&mut o, "differential")?,
            escalators: match o.peek("escalators") {
                None => Vec::new(),
                Some(_) => each(&mut o, "escalators", |mut row| {
                    let one = Escalator {
                        property: id(&mut row, "property")?,
                        from: micro(&mut row, "from")?,
                        step: micro(&mut row, "step")?,
                        usd: micro(&mut row, "usd")?,
                    };
                    if one.step.0 <= 0 {
                        return bad(&row, "a step has to be more than nothing");
                    }
                    row.finish()?;
                    Ok(one)
                })?,
            },
        },
        1 => Pricing::Netback {
            index: id(&mut o, "index")?,
            window: window(&mut o, "window")?,
            deductions: numbers(&mut o, "deductions", "what", |row| amount(row, "usd"))?,
        },
        2 => Pricing::RackMinus {
            rack: id(&mut o, "rack")?,
            minus: micro(&mut o, "minus")?,
        },
        3 => Pricing::Fixed {
            usd: micro(&mut o, "usd")?,
        },
        _ => Pricing::TollingFee {
            usd: micro(&mut o, "usd")?,
            owner_of_feed: id(&mut o, "owner_of_feed")?,
        },
    };
    o.finish()?;
    Ok(price)
}

fn place(o: &mut Fields<'_>) -> R<Place> {
    let names = ["port", "pipeline", "tank", "rack"];
    let Some(name) = names.into_iter().find(|name| o.peek(name).is_some()) else {
        if o.names().is_empty() {
            return missing(o, "port, pipeline, tank or rack");
        }
        return bad(o, "is no port, no pipeline, no tank and no rack");
    };
    Ok(match name {
        "port" => Place::Port(id(o, name)?),
        "pipeline" => Place::Pipeline(id(o, name)?),
        "tank" => Place::Tank(id(o, name)?),
        _ => Place::Rack(id(o, name)?),
    })
}

fn quantity(o: &mut Fields<'_>, k: &str) -> R<Quantity> {
    let mut o = sub(o, k)?;
    let quantity = Quantity {
        from: amount(&mut o, "from_bbl")?,
        to: amount(&mut o, "to_bbl")?,
        measure: o.pick("measure", Measure::WORDS)?,
    };
    if quantity.from > quantity.to || quantity.to.0 == 0 {
        return bad(&o, "is no quantity");
    }
    o.finish()?;
    Ok(quantity)
}

fn material(o: &mut Fields<'_>) -> R<Material> {
    if o.peek("grade").is_none() {
        return Ok(Material::Product(id(o, "product")?));
    }
    let (grade, origin) = (id(o, "grade")?, id(o, "origin")?);
    let mut o = sub(o, "assay")?;
    let assay = each(&mut o, "properties", |mut row| {
        let one = Spread {
            property: id(&mut row, "property")?,
            p10: micro(&mut row, "p10")?,
            p50: micro(&mut row, "p50")?,
            p90: micro(&mut row, "p90")?,
        };
        // A crude is never the same twice (E066).
        if one.p10 >= one.p90 || one.p50 < one.p10 || one.p50 > one.p90 {
            return bad(&row, "is one number and no distribution");
        }
        row.finish()?;
        Ok(one)
    })?;
    if assay.is_empty() {
        return missing(&o, "properties");
    }
    let source = id(&mut o, "source")?;
    o.finish()?;
    Ok(Material::Crude {
        grade,
        origin,
        source,
        assay,
    })
}

fn options(o: &mut Fields<'_>) -> R<Vec<EmbeddedOption>> {
    if o.peek("options").is_none() {
        return Ok(Vec::new());
    }
    each(o, "options", |mut o| {
        // INV-MKT-06: a choice that nobody pays for is written down as one.
        if o.peek("premium_usd_a_bbl").is_none() {
            return missing(&o, "premium_usd_a_bbl");
        }
        let words = [
            "window_choice",
            "volume_tolerance",
            "nomination_timing",
            "last_look",
            "cancellation",
        ];
        let n = o.pick("right", &[0, 1, 2, 3, 4].map(|n: usize| (words[n], n)))?;
        let right = match n {
            0 => {
                let row = format!("{} windows", o.row());
                let mut windows = Vec::new();
                for item in o.list("windows")? {
                    let wrapped = JsonValue::Object(vec![("window".into(), item.clone())]);
                    windows.push(window(&mut Fields::open(&row, &wrapped)?, "window")?);
                }
                if windows.is_empty() {
                    return missing(&o, "windows");
                }
                Right::Window(windows)
            }
            1 => Right::Volume(whole(&mut o, "band_bps", 1, 10_000)?),
            2 => Right::Timing(whole(&mut o, "days_before", 0, 400)?),
            3 => Right::LastLook(id(&mut o, "quote_policy")?),
            _ => Right::Cancel(amount(&mut o, "fee_usd")?),
        };
        let option = EmbeddedOption {
            holder_buys: o.pick("holder", &[("buyer", true), ("seller", false)])?,
            premium: amount(&mut o, "premium_usd_a_bbl")?,
            right,
        };
        o.finish()?;
        Ok(option)
    })
}

/// What goes where. `more` is what stands beside it.
fn goods(o: &mut Fields<'_>, more: Shape) -> R<Leg> {
    if o.peek("leg").is_none() {
        return missing(o, "leg");
    }
    let name: KeyToken = id(o, "leg")?;
    let row = format!("{} leg {name}", o.row());
    o.rename(&row);
    let what = if ["grade", "origin", "assay"]
        .iter()
        .any(|k| o.peek(k).is_some())
    {
        CRUDE
    } else {
        PRODUCT
    };
    let over_a_port = |k: &str| {
        let place = o.peek(k);
        place.is_some_and(|p| p.get("port").is_some() || p.get("on_board_at").is_some())
    };
    let sea = if over_a_port("delivery") || over_a_port("risk_of_loss") {
        BY_SEA
    } else {
        NOTHING
    };
    let mut named = LEG;
    named.0 = &LEG.0[1..];
    demand(o, &[named, what, sea, more])?;

    let incoterm = match o.peek("incoterm") {
        None => None,
        Some(_) => {
            let mut o = sub(o, "incoterm")?;
            let code = o.pick("code", IncotermCode::WORDS)?;
            let edition: u16 = whole(&mut o, "edition", 2020, 2020)?;
            o.finish()?;
            Some(Incoterm { code, edition })
        }
    };
    let title = {
        let mut o = sub(o, "title_transfer")?;
        let title = match o.peek("kept_by") {
            Some(_) => Title::KeptBy(id(&mut o, "kept_by")?),
            None => Title::With(o.pick("with", Event::WORDS)?),
        };
        o.finish()?;
        title
    };
    let risk = {
        let mut o = sub(o, "risk_of_loss")?;
        let risk = match o.peek("on_board_at") {
            Some(_) => Risk::OnBoard(id(&mut o, "on_board_at")?),
            None => Risk::At(place(&mut o)?),
        };
        o.finish()?;
        risk
    };
    if let Some(Incoterm { code, .. }) = incoterm
        && code.on_board() != matches!(risk, Risk::OnBoard(_))
    {
        let what = "and the risk passes elsewhere: a contract that wants that names no Incoterm";
        return bad(o, format!("says {} {what}", code.word()));
    }
    let delivery = {
        let mut o = sub(o, "delivery")?;
        let delivery = place(&mut o)?;
        o.finish()?;
        delivery
    };
    if let Some(Incoterm { code, .. }) = incoterm
        && code.on_arrival()
        && !matches!(&risk, Risk::At(place) if *place == delivery)
    {
        let what = "and the risk does not pass where the goods are delivered";
        return bad(o, format!("says {} {what}", code.word()));
    }
    let quality = {
        let mut o = sub(o, "quality")?;
        let quality = Quality {
            specification: id(&mut o, "specification")?,
            test_method: id(&mut o, "test_method")?,
            inspection: o.pick("inspection", Inspector::WORDS)?,
        };
        o.finish()?;
        quality
    };
    let leg = Leg {
        leg: name,
        from: id(o, "from")?,
        to: id(o, "to")?,
        material: material(o)?,
        quantity: quantity(o, "quantity")?,
        quality,
        delivery,
        incoterm,
        title,
        risk,
        demurrage: match o.peek("demurrage_usd_a_day") {
            None => None,
            Some(_) => Some(amount(o, "demurrage_usd_a_day")?),
        },
    };
    if leg.from == leg.to {
        return bad(o, "goes from a party to itself");
    }
    Ok(leg)
}

fn leg(mut o: Fields<'_>) -> R<Leg> {
    let leg = goods(&mut o, NOTHING)?;
    o.finish()?;
    Ok(leg)
}

fn priced(mut o: Fields<'_>) -> R<Priced> {
    let priced = Priced {
        leg: goods(&mut o, PRICE)?,
        price: pricing(&mut o, "price")?,
        options: options(&mut o)?,
    };
    o.finish()?;
    Ok(priced)
}

/// A list that has to have at least so many.
fn least<T>(o: &Fields<'_>, k: &str, list: Vec<T>, least: usize) -> R<Vec<T>> {
    if list.len() < least {
        return missing(o, &format!("{k}[{}]", list.len()));
    }
    Ok(list)
}

fn legs(o: &mut Fields<'_>, k: &str) -> R<Vec<Priced>> {
    let legs = each(o, k, priced)?;
    least(o, k, legs, 1)
}

fn payment(o: &mut Fields<'_>) -> R<Payment> {
    let mut o = sub(o, "payment")?;
    let due = match o.peek("day_of_next_month") {
        // Every month has a day 28.
        Some(_) => Due::NextMonth(whole(&mut o, "day_of_next_month", 1, 28)?),
        None => Due::After {
            days: whole(&mut o, "days", 0, 400)?,
            event: o.pick("after", Event::WORDS)?,
        },
    };
    let instrument = o.pick("instrument", CreditInstrument::WORDS)?;
    o.finish()?;
    Ok(Payment { due, instrument })
}

fn hedge(o: &mut Fields<'_>) -> R<Hedge> {
    let instrument: Instrument = o.pick("instrument", Instrument::WORDS)?;
    let underlying = each(o, "underlying", |mut row| {
        let pair = (id(&mut row, "index")?, micro(&mut row, "weight")?);
        row.finish()?;
        Ok(pair)
    })?;
    // A crack or a basis lies between two indices or more.
    let count = match instrument {
        Instrument::CrackSwap | Instrument::BasisSwap => 2,
        _ => 1,
    };
    let underlying = least(o, "underlying", underlying, count)?;
    let option = match o.peek("exercise") {
        None => None,
        Some(_) => {
            let mut o = sub(o, "exercise")?;
            let option = (
                o.pick("right", OptionRight::WORDS)?,
                o.pick("when", Exercise::WORDS)?,
                amount(&mut o, "premium_usd")?,
            );
            o.finish()?;
            Some(option)
        }
    };
    let margin = match o.peek("margin") {
        None => None,
        Some(_) => {
            let mut o = sub(o, "margin")?;
            let margin = (
                amount(&mut o, "initial_usd")?,
                amount(&mut o, "maintenance_usd")?,
            );
            o.finish()?;
            Some(margin)
        }
    };
    Ok(Hedge {
        instrument,
        underlying,
        amount: amount(o, "amount")?,
        unit: id(o, "unit")?,
        fixed: micro(o, "fixed_usd")?,
        settlement: o.pick("settlement", Settlement::WORDS)?,
        option,
        margin,
    })
}

fn credit(o: &mut Fields<'_>) -> R<Credit> {
    let keys = |o: &mut Fields<'_>, k: &str| -> R<Vec<KeyToken>> {
        let texts = o.texts(k)?;
        let keys: Result<Vec<_>, _> = texts.iter().map(|text| text.parse()).collect();
        match keys {
            Ok(keys) => Ok(keys),
            Err(why) => bad(o, format!("`{k}`: {why}")),
        }
    };
    Ok(Credit {
        limit: amount(o, "limit_usd")?,
        covenants: match o.peek("covenants") {
            None => Vec::new(),
            Some(_) => keys(o, "covenants")?,
        },
        advance_rates: match o.peek("advance_rates") {
            None => Vec::new(),
            Some(_) => numbers(o, "advance_rates", "collateral", |row| {
                whole(row, "bps", 0, 10_000)
            })?,
        },
        drawn_by: match o.peek("drawn_by") {
            None => None,
            Some(_) => {
                let papers = (id(o, "drawn_by")?, keys(o, "against")?);
                if papers.1.is_empty() {
                    return missing(o, "against[0]");
                }
                Some(papers)
            }
        },
    })
}

/// Whether the price is one of the day on which the barrels are bought back. A window may reach five days beyond it, so that a holiday does not empty it.
const fn of_that_day(price: &Pricing) -> bool {
    match price {
        Pricing::IndexAverage { window, .. } | Pricing::Netback { window, .. } => matches!(
            window,
            Window::Days {
                around: Event::Termination | Event::Delivery,
                first: -5..=5,
                last: -5..=5,
                ..
            }
        ),
        Pricing::RackMinus { .. } => true,
        Pricing::Fixed { .. } | Pricing::TollingFee { .. } => false,
    }
}

fn terms(o: &mut Fields<'_>, kind: Kind) -> R<Terms> {
    let sale = |o: &mut Fields<'_>| -> R<Sale> {
        Ok(Sale {
            legs: legs(o, "legs")?,
            payment: payment(o)?,
        })
    };
    Ok(match kind {
        Kind::CrudeOffer => Terms::CrudeOffer(sale(o)?),
        Kind::TermSupply => {
            let take = Take {
                or_pay: whole(o, "take_or_pay_bps", 0, 10_000)?,
                nominate_by: whole(o, "nominate_by_day", 1, 28)?,
            };
            let sale = sale(o)?;
            // Who buys by the term does not know today how much is needed then.
            let gives = |option: &EmbeddedOption| matches!(option.right, Right::Volume(_));
            if !sale.legs.iter().any(|leg| leg.options.iter().any(gives)) {
                return missing(o, "volume_tolerance");
            }
            Terms::TermSupply(sale, take)
        }
        Kind::ProductSale => {
            let channel = o.pick("channel", Channel::WORDS)?;
            Terms::ProductSale(sale(o)?, channel)
        }
        Kind::Nomination => Terms::Nomination(Shipment {
            carrier: id(o, "carrier")?,
            line: id(o, "line")?,
            monthly: quantity(o, "monthly")?,
            batch_cycle: id(o, "batch_cycle")?,
        }),
        Kind::Exchange => {
            let legs = each(o, "legs", leg)?;
            let legs = least(o, "legs", legs, 2)?;
            // Goods go both ways, or it is a sale in two parts.
            let back = |one: &Leg| legs.iter().any(|two| one.from == two.to);
            if !legs.iter().all(back) {
                return bad(o, "is no exchange: somebody delivers and gets nothing back");
            }
            Terms::Exchange(Swap {
                legs,
                differential: pricing(o, "differential")?,
                balance: o.pick("balance", Balance::WORDS)?,
            })
        }
        Kind::SupplyAndOfftake => {
            let repurchase = pricing(o, "repurchase")?;
            // §31.7: at the price of that day.
            if !of_that_day(&repurchase) {
                return bad(o, "the barrels are bought back at a price of another day");
            }
            Terms::SupplyAndOfftake(Offtake {
                inlet: legs(o, "inlet")?,
                outlet: legs(o, "outlet")?,
                true_up_day: whole(o, "true_up_day", 1, 28)?,
                fee: micro(o, "fee_usd_a_bbl")?,
                repurchase,
            })
        }
        Kind::Hedge => Terms::Hedge(hedge(o)?),
        Kind::CreditLine => Terms::CreditLine(credit(o)?),
        Kind::LetterOfCredit => Terms::LetterOfCredit(credit(o)?),
        Kind::Guarantee => Terms::Guarantee(credit(o)?),
    })
}

/// Every party that the terms name.
fn named(terms: &Terms) -> Vec<&PartyId> {
    let mut all = Vec::new();
    for leg in terms.legs() {
        all.extend([&leg.from, &leg.to]);
        if let Title::KeptBy(party) = &leg.title {
            all.push(party);
        }
    }
    let more = match terms {
        Terms::Exchange(swap) => Some(&swap.differential),
        _ => None,
    };
    let prices = terms.priced().into_iter().map(|one| &one.price);
    for price in prices.chain(more) {
        if let Pricing::TollingFee { owner_of_feed, .. } = price {
            all.push(owner_of_feed);
        }
    }
    match terms {
        Terms::Nomination(one) => all.push(&one.carrier),
        Terms::CreditLine(one) | Terms::LetterOfCredit(one) | Terms::Guarantee(one) => {
            all.extend(one.drawn_by.iter().map(|(party, _)| party));
        }
        _ => {}
    }
    all
}

impl Contract {
    pub fn parse(text: &str) -> R<Self> {
        let json = JsonValue::parse(text);
        let json = json.map_err(|why| FieldError::new("the file", why.to_string()))?;
        Self::from_json(&json)
    }

    pub fn from_json(json: &JsonValue) -> R<Self> {
        let mut o = Fields::open("the contract", json)?;
        if o.peek("kind").is_none() {
            return missing(&o, "kind");
        }
        let kind: Kind = o.pick("kind", Kind::WORDS)?;
        let mut head = HEAD;
        head.0 = &["format", "id", "parties", "first_day", "last_day"];
        let is_option = o.peek("instrument").and_then(JsonValue::as_str) == Some("option");
        let option = if is_option { OPTION } else { NOTHING };
        demand(&o, &[head, shape(kind), option])?;
        if o.text("format")? != FORMAT {
            return bad(&o, format!("is no {FORMAT}"));
        }
        let id: forl_types::ContractId = id(&mut o, "id")?;
        o.rename(id.as_str());
        let (first_day, last_day) = (day(&mut o, "first_day")?, day(&mut o, "last_day")?);
        if first_day > last_day {
            return bad(&o, "ends before it begins");
        }
        let parties = each(&mut o, "parties", |mut row| {
            let party = (self::id(&mut row, "party")?, row.pick("role", Role::WORDS)?);
            row.finish()?;
            Ok(party)
        })?;
        for (n, (party, _)) in parties.iter().enumerate() {
            if parties[..n].iter().any(|(other, _)| other == party) {
                return bad(&o, format!("names {party} twice"));
            }
        }
        if parties.len() < 2 {
            return missing(&o, &format!("parties[{}]", parties.len()));
        }
        let terms = terms(&mut o, kind)?;
        for party in named(&terms) {
            if !parties.iter().any(|(one, _)| one == party) {
                return bad(&o, format!("{party} is no party to it"));
            }
        }
        let names = terms.legs().into_iter().map(|leg| &leg.leg);
        let names: Vec<_> = names.collect();
        for (n, name) in names.iter().enumerate() {
            if names[..n].contains(name) {
                return bad(&o, format!("has two legs {name}"));
            }
        }
        o.finish()?;
        Ok(Self {
            id,
            parties,
            first_day,
            last_day,
            terms,
        })
    }
}
