//! A contract as the file that says the same. There is one such text for each contract, and its digest names the contract.

use crate::option::{EmbeddedOption, Right};
use crate::price::{Micro, Pricing, Window};
use crate::read::FORMAT;
use crate::terms::{
    Contract, Credit, Due, Hedge, Leg, Material, Payment, Place, Priced, Quantity, Risk, Terms,
    Title,
};
use forl_types::{Digest32, JsonValue, KeyToken};

fn obj<const N: usize>(fields: [(&str, JsonValue); N]) -> JsonValue {
    JsonValue::Object(fields.map(|(k, v)| (k.to_owned(), v)).into())
}

fn text<T: ToString>(what: T) -> JsonValue {
    JsonValue::String(what.to_string())
}

fn number<T: ToString>(what: T) -> JsonValue {
    JsonValue::Number(what.to_string())
}

fn list<T>(items: &[T], write: impl Fn(&T) -> JsonValue) -> JsonValue {
    JsonValue::Array(items.iter().map(write).collect())
}

/// One field more, if there is something to say.
fn with(json: JsonValue, k: &str, more: Option<JsonValue>) -> JsonValue {
    let JsonValue::Object(mut fields) = json else {
        return json;
    };
    fields.extend(more.map(|v| (k.to_owned(), v)));
    JsonValue::Object(fields)
}

fn pairs<T: std::fmt::Display>(items: &[(KeyToken, T)], name: &str, value: &str) -> JsonValue {
    list(items, |(k, v)| obj([(name, text(k)), (value, number(v))]))
}

fn window(window: &Window) -> JsonValue {
    match window {
        Window::Month { later } => obj([("months_after_delivery", number(later))]),
        Window::Days {
            around,
            first,
            last,
            quoted,
        } => obj([
            ("around", text(around.word())),
            ("first_day", number(first)),
            ("last_day", number(last)),
            (
                "counting",
                text(if *quoted { "quoted_days" } else { "all_days" }),
            ),
        ]),
    }
}

fn pricing(price: &Pricing) -> JsonValue {
    match price {
        Pricing::IndexAverage {
            index,
            window: days,
            differential,
            escalators,
        } => {
            let more = (!escalators.is_empty()).then(|| {
                list(escalators, |one| {
                    obj([
                        ("property", text(&one.property)),
                        ("from", number(one.from)),
                        ("step", number(one.step)),
                        ("usd", number(one.usd)),
                    ])
                })
            });
            let json = obj([
                ("formula", text("index_average")),
                ("index", text(index)),
                ("window", window(days)),
                ("differential", number(differential)),
            ]);
            with(json, "escalators", more)
        }
        Pricing::Netback {
            index,
            window: days,
            deductions,
        } => obj([
            ("formula", text("netback")),
            ("index", text(index)),
            ("window", window(days)),
            ("deductions", pairs(deductions, "what", "usd")),
        ]),
        Pricing::RackMinus { rack, minus } => obj([
            ("formula", text("rack_minus")),
            ("rack", text(rack)),
            ("minus", number(minus)),
        ]),
        Pricing::Fixed { usd } => obj([("formula", text("fixed")), ("usd", number(usd))]),
        Pricing::TollingFee { usd, owner_of_feed } => obj([
            ("formula", text("tolling_fee")),
            ("usd", number(usd)),
            ("owner_of_feed", text(owner_of_feed)),
        ]),
    }
}

fn place(place: &Place) -> JsonValue {
    match place {
        Place::Port(port) => obj([("port", text(port))]),
        Place::Pipeline(point) => obj([("pipeline", text(point))]),
        Place::Tank(tank) => obj([("tank", text(tank))]),
        Place::Rack(rack) => obj([("rack", text(rack))]),
    }
}

fn quantity(quantity: &Quantity) -> JsonValue {
    obj([
        ("from_bbl", number(quantity.from)),
        ("to_bbl", number(quantity.to)),
        ("measure", text(quantity.measure.word())),
    ])
}

fn option(option: &EmbeddedOption) -> JsonValue {
    let (k, v) = match &option.right {
        Right::Window(windows) => ("windows", list(windows, window)),
        Right::Volume(bps) => ("band_bps", number(bps)),
        Right::Timing(days) => ("days_before", number(days)),
        Right::LastLook(policy) => ("quote_policy", text(policy)),
        Right::Cancel(usd) => ("fee_usd", number(usd)),
    };
    let holder = if option.holder_buys {
        "buyer"
    } else {
        "seller"
    };
    obj([
        ("right", text(option.right.word())),
        (k, v),
        ("holder", text(holder)),
        ("premium_usd_a_bbl", number(option.premium)),
    ])
}

fn leg(leg: &Leg) -> JsonValue {
    let head = obj([
        ("leg", text(&leg.leg)),
        ("from", text(&leg.from)),
        ("to", text(&leg.to)),
    ]);
    let json = match &leg.material {
        Material::Product(product) => with(head, "product", Some(text(product))),
        Material::Crude {
            grade,
            origin,
            source,
            assay,
        } => {
            let properties = list(assay, |one| {
                obj([
                    ("property", text(&one.property)),
                    ("p10", number(one.p10)),
                    ("p50", number(one.p50)),
                    ("p90", number(one.p90)),
                ])
            });
            let assay = obj([("source", text(source)), ("properties", properties)]);
            let json = with(head, "grade", Some(text(grade)));
            let json = with(json, "origin", Some(text(origin)));
            with(json, "assay", Some(assay))
        }
    };
    let quality = obj([
        ("specification", text(&leg.quality.specification)),
        ("test_method", text(&leg.quality.test_method)),
        ("inspection", text(leg.quality.inspection.word())),
    ]);
    let incoterm = leg.incoterm.map(|one| {
        obj([
            ("code", text(one.code.word())),
            ("edition", number(one.edition)),
        ])
    });
    let title = match &leg.title {
        Title::With(event) => obj([("with", text(event.word()))]),
        Title::KeptBy(party) => obj([("kept_by", text(party))]),
    };
    let risk = match &leg.risk {
        Risk::OnBoard(port) => obj([("on_board_at", text(port))]),
        Risk::At(at) => place(at),
    };
    let rest = [
        ("quantity", Some(quantity(&leg.quantity))),
        ("quality", Some(quality)),
        ("delivery", Some(place(&leg.delivery))),
        ("incoterm", incoterm),
        ("title_transfer", Some(title)),
        ("risk_of_loss", Some(risk)),
        ("demurrage_usd_a_day", leg.demurrage.map(number)),
    ];
    rest.into_iter()
        .fold(json, |json, (k, more)| with(json, k, more))
}

fn priced(one: &Priced) -> JsonValue {
    let json = with(leg(&one.leg), "price", Some(pricing(&one.price)));
    let options = (!one.options.is_empty()).then(|| list(&one.options, option));
    with(json, "options", options)
}

fn payment(payment: Payment) -> JsonValue {
    let instrument = ("instrument", text(payment.instrument.word()));
    match payment.due {
        Due::NextMonth(day) => obj([("day_of_next_month", number(day)), instrument]),
        Due::After { event, days } => obj([
            ("days", number(days)),
            ("after", text(event.word())),
            instrument,
        ]),
    }
}

fn hedge(hedge: &Hedge) -> Vec<(&'static str, Option<JsonValue>)> {
    let underlying = list(&hedge.underlying, |(index, weight)| {
        obj([("index", text(index)), ("weight", number(weight))])
    });
    let exercise = hedge.option.map(|(right, when, premium)| {
        obj([
            ("right", text(right.word())),
            ("when", text(when.word())),
            ("premium_usd", number(premium)),
        ])
    });
    let margin = hedge.margin.map(|(initial, maintenance)| {
        obj([
            ("initial_usd", number(initial)),
            ("maintenance_usd", number(maintenance)),
        ])
    });
    vec![
        ("instrument", Some(text(hedge.instrument.word()))),
        ("underlying", Some(underlying)),
        ("amount", Some(number(hedge.amount))),
        ("unit", Some(text(hedge.unit.as_str()))),
        ("fixed_usd", Some(number(hedge.fixed))),
        ("settlement", Some(text(hedge.settlement.word()))),
        ("exercise", exercise),
        ("margin", margin),
    ]
}

fn credit(credit: &Credit) -> Vec<(&'static str, Option<JsonValue>)> {
    let keys = |keys: &[KeyToken]| list(keys, |k| text(k.as_str()));
    let (by, against) = match &credit.drawn_by {
        None => (None, None),
        Some((by, papers)) => (Some(text(by)), Some(keys(papers))),
    };
    // Whoever may draw on it has been promised nothing else.
    let covenants = by.is_none().then(|| keys(&credit.covenants));
    let rates = &credit.advance_rates;
    let rates = by.is_none().then(|| pairs(rates, "collateral", "bps"));
    vec![
        ("limit_usd", Some(number(credit.limit))),
        ("covenants", covenants),
        ("advance_rates", rates),
        ("drawn_by", by),
        ("against", against),
    ]
}

fn terms(terms: &Terms) -> Vec<(&'static str, Option<JsonValue>)> {
    let sale = |sale: &crate::Sale| {
        vec![
            ("legs", Some(list(&sale.legs, priced))),
            ("payment", Some(payment(sale.payment))),
        ]
    };
    match terms {
        Terms::CrudeOffer(one) => sale(one),
        Terms::TermSupply(one, take) => {
            let mut fields = sale(one);
            fields.push(("take_or_pay_bps", Some(number(take.or_pay))));
            fields.push(("nominate_by_day", Some(number(take.nominate_by))));
            fields
        }
        Terms::ProductSale(one, channel) => {
            let mut fields = sale(one);
            fields.push(("channel", Some(text(channel.word()))));
            fields
        }
        Terms::Nomination(one) => vec![
            ("carrier", Some(text(&one.carrier))),
            ("line", Some(text(&one.line))),
            ("monthly", Some(quantity(&one.monthly))),
            ("batch_cycle", Some(text(&one.batch_cycle))),
        ],
        Terms::Exchange(one) => vec![
            ("legs", Some(list(&one.legs, leg))),
            ("differential", Some(pricing(&one.differential))),
            ("balance", Some(text(one.balance.word()))),
        ],
        Terms::SupplyAndOfftake(one) => vec![
            ("inlet", Some(list(&one.inlet, priced))),
            ("outlet", Some(list(&one.outlet, priced))),
            ("true_up_day", Some(number(one.true_up_day))),
            ("fee_usd_a_bbl", Some(number(one.fee))),
            ("repurchase", Some(pricing(&one.repurchase))),
        ],
        Terms::Hedge(one) => hedge(one),
        Terms::CreditLine(one) | Terms::LetterOfCredit(one) | Terms::Guarantee(one) => credit(one),
    }
}

impl Contract {
    #[must_use]
    pub fn to_json(&self) -> JsonValue {
        let parties = list(&self.parties, |(party, role)| {
            obj([("party", text(party)), ("role", text(role.word()))])
        });
        let head = obj([
            ("format", text(FORMAT)),
            ("id", text(&self.id)),
            ("kind", text(self.terms.kind().word())),
            ("parties", parties),
            ("first_day", text(self.first_day)),
            ("last_day", text(self.last_day)),
        ]);
        let rest = terms(&self.terms).into_iter();
        rest.fold(head, |json, (k, more)| with(json, k, more))
    }

    /// The name of these terms: another number anywhere in them gives another one.
    #[must_use]
    pub fn digest(&self) -> Digest32 {
        Digest32::of(FORMAT, self.to_json().render().as_bytes())
    }
}

impl Micro {
    /// As a file has it.
    #[must_use]
    pub fn to_json(self) -> JsonValue {
        number(self)
    }
}
