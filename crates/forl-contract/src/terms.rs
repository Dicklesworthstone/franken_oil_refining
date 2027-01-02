//! The terms of a contract, as data (plan §29.2). They do not change once two parties have signed. What happens under them is the business of the ledger.

use crate::option::EmbeddedOption;
use crate::price::{Facts, Micro, Pricing};
use forl_qty::{Ideality, MeasureUnitId, StdTemp, VolumeBasis, VolumeStage};
use forl_types::{
    CivilDate, ContractId, FactorId, GradeToken, KeyToken, PartyId, SourceId, TankId,
};
use std::collections::BTreeSet;

/// An enum whose variants a file spells as one word each.
macro_rules! words {
    ($($(#[$doc:meta])* $name:ident { $($variant:ident = $word:literal,)+ })+) => {$(
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
        pub enum $name { $($variant,)+ }

        impl $name {
            pub const WORDS: &'static [(&'static str, Self)] = &[$(($word, Self::$variant),)+];

            #[must_use]
            pub const fn word(self) -> &'static str {
                match self { $(Self::$variant => $word,)+ }
            }
        }
    )+};
}

words! {
    /// `ContractKind`. Credit comes in three kinds, and the plan counts them as one.
    Kind {
        CrudeOffer = "crude_offer",
        TermSupply = "term_supply",
        ProductSale = "product_sale",
        Nomination = "nomination",
        Exchange = "exchange",
        SupplyAndOfftake = "supply_and_offtake",
        Hedge = "hedge",
        CreditLine = "credit_line",
        LetterOfCredit = "letter_of_credit",
        Guarantee = "guarantee",
    }
    Family {
        Physical = "physical",
        Nomination = "nomination",
        Exchange = "exchange",
        SupplyAndOfftake = "supply_and_offtake",
        Financial = "financial",
        Credit = "credit",
    }
    Role {
        Refiner = "refiner",
        Supplier = "supplier",
        Customer = "customer",
        Intermediator = "intermediator",
        ExchangePartner = "exchange_partner",
        StorageCustomer = "storage_customer",
        Carrier = "carrier",
        Bank = "bank",
        Counterparty = "counterparty",
    }
    /// What can happen under a contract. The day of loading is that of the bill of lading.
    Event {
        Nomination = "nomination",
        Readiness = "notice_of_readiness",
        Loading = "loading",
        Discharge = "discharge",
        Delivery = "delivery",
        Documents = "documents",
        Invoice = "invoice",
        Payment = "payment",
        Default = "default",
        Cure = "cure",
        Termination = "termination",
    }
    /// The eleven rules of Incoterms 2020.
    IncotermCode {
        Exw = "EXW",
        Fca = "FCA",
        Cpt = "CPT",
        Cip = "CIP",
        Dap = "DAP",
        Dpu = "DPU",
        Ddp = "DDP",
        Fas = "FAS",
        Fob = "FOB",
        Cfr = "CFR",
        Cif = "CIF",
    }
    /// How barrels are counted.
    Measure {
        Gsv60F = "gross_60F",
        Nsv60F = "net_60F",
        Gsv15C = "gross_15C",
        Nsv15C = "net_15C",
    }
    /// Who measures the goods, so that both sides take the result.
    Inspector {
        Independent = "independent",
        Seller = "seller",
        Buyer = "buyer",
    }
    Channel {
        RackBranded = "rack_branded",
        RackUnbranded = "rack_unbranded",
        BulkPipeline = "bulk_pipeline",
        ExportCargo = "export_cargo",
        TermOfftake = "term_offtake",
        Dedicated = "dedicated_customer",
        Specialty = "specialty_buyer",
    }
    CreditInstrument {
        Open = "open_account",
        LetterOfCredit = "letter_of_credit",
        Prepaid = "prepaid",
    }
    Balance {
        InKind = "in_kind",
        Cash = "cash",
    }
    Instrument {
        Future = "future",
        Swap = "swap",
        CrackSwap = "crack_swap",
        BasisSwap = "basis_swap",
        Option = "option",
        RinForward = "rin_forward",
    }
    Settlement {
        Cash = "cash",
        Physical = "physical",
    }
    OptionRight {
        Call = "call",
        Put = "put",
    }
    Exercise {
        AtExpiry = "at_expiry",
        AnyDay = "any_day",
        Average = "average",
    }
}

impl Kind {
    #[must_use]
    pub const fn family(self) -> Family {
        match self {
            Self::CrudeOffer | Self::TermSupply | Self::ProductSale => Family::Physical,
            Self::Nomination => Family::Nomination,
            Self::Exchange => Family::Exchange,
            Self::SupplyAndOfftake => Family::SupplyAndOfftake,
            Self::Hedge => Family::Financial,
            Self::CreditLine | Self::LetterOfCredit | Self::Guarantee => Family::Credit,
        }
    }
}

impl IncotermCode {
    /// The risk passes when the goods are on board in the port of shipment, whoever pays the freight.
    #[must_use]
    pub const fn on_board(self) -> bool {
        matches!(self, Self::Fob | Self::Cfr | Self::Cif)
    }

    /// The risk passes where the goods are delivered, at the end of the journey.
    #[must_use]
    pub const fn on_arrival(self) -> bool {
        matches!(self, Self::Dap | Self::Dpu | Self::Ddp)
    }
}

impl Measure {
    #[must_use]
    pub const fn basis(self) -> VolumeBasis {
        let (std60, std15) = (StdTemp::Std60F, StdTemp::Std15C);
        let stage = match self {
            Self::Gsv60F => VolumeStage::Gsv { std: std60 },
            Self::Nsv60F => VolumeStage::Nsv { std: std60 },
            Self::Gsv15C => VolumeStage::Gsv { std: std15 },
            Self::Nsv15C => VolumeStage::Nsv { std: std15 },
        };
        VolumeBasis::new(stage, Ideality::Measured)
    }
}

/// So many barrels at least, and so many at most.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Quantity {
    pub from: Micro,
    pub to: Micro,
    pub measure: Measure,
}

/// One property of a crude, as its assay knows it: nine cargoes in ten are above `p10`, and one in ten is above `p90`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Spread {
    pub property: KeyToken,
    pub p10: Micro,
    pub p50: Micro,
    pub p90: Micro,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Material {
    Crude {
        grade: GradeToken,
        origin: KeyToken,
        source: SourceId,
        assay: Vec<Spread>,
    },
    Product(KeyToken),
}

/// The specification that the goods have to meet, in one of its editions, and how that is found out.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Quality {
    pub specification: KeyToken,
    pub test_method: KeyToken,
    pub inspection: Inspector,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Place {
    Port(KeyToken),
    Pipeline(KeyToken),
    Tank(TankId),
    Rack(KeyToken),
}

/// Who delivers how far, and who pays for what. It says nothing about title.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Incoterm {
    pub code: IncotermCode,
    pub edition: u16,
}

/// When the goods begin to belong to the one who gets them.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Title {
    With(Event),
    /// They belong to this party until another contract says otherwise.
    KeptBy(PartyId),
}

/// Where a loss begins to be that of the one who gets the goods.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Risk {
    /// On board, in the port of shipment.
    OnBoard(KeyToken),
    /// Where they are handed over.
    At(Place),
}

/// Goods that go from one party to another.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Leg {
    pub leg: KeyToken,
    pub from: PartyId,
    pub to: PartyId,
    pub material: Material,
    pub quantity: Quantity,
    pub quality: Quality,
    pub delivery: Place,
    pub incoterm: Option<Incoterm>,
    pub title: Title,
    pub risk: Risk,
    /// Dollars for each day that a ship waits too long. A leg over a port has it.
    pub demurrage: Option<Micro>,
}

/// Goods, and what they cost. The legs of an exchange have no price: they pay for each other.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Priced {
    pub leg: Leg,
    pub price: Pricing,
    pub options: Vec<EmbeddedOption>,
}

/// When to pay.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Due {
    After {
        event: Event,
        days: u16,
    },
    /// On this day of the month after delivery.
    NextMonth(u8),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Payment {
    pub due: Due,
    pub instrument: CreditInstrument,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Sale {
    pub legs: Vec<Priced>,
    pub payment: Payment,
}

/// What a supply by the term asks of its buyer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Take {
    /// The part that is paid for whether it is taken or not, in hundredths of a percent.
    pub or_pay: u16,
    /// The day of the month before by which the buyer says how much comes.
    pub nominate_by: u8,
}

/// What a shipper asks of a carrier.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Shipment {
    pub carrier: PartyId,
    pub line: KeyToken,
    pub monthly: Quantity,
    pub batch_cycle: KeyToken,
}

/// Goods here for goods there.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Swap {
    pub legs: Vec<Leg>,
    pub differential: Pricing,
    pub balance: Balance,
}

/// Somebody else owns what is in the tanks.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Offtake {
    pub inlet: Vec<Priced>,
    pub outlet: Vec<Priced>,
    /// The day of the month on which both sides settle what was estimated.
    pub true_up_day: u8,
    /// Dollars a barrel.
    pub fee: Micro,
    /// What the refiner pays for the barrels in the tanks when it ends: a price of that day.
    pub repurchase: Pricing,
}

/// A swap is settled on the average of the quotes from the first to the last day of the contract, everything else at its last day.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hedge {
    pub instrument: Instrument,
    /// Each index, and how often it counts in one unit. What is sold short counts below nothing.
    pub underlying: Vec<(FactorId, Micro)>,
    pub amount: Micro,
    pub unit: MeasureUnitId,
    /// Dollars a unit: the fixed side, or the price at which an option is exercised.
    pub fixed: Micro,
    pub settlement: Settlement,
    /// Only an option has one: the right, how it is exercised, and what was paid for it by the unit.
    pub option: Option<(OptionRight, Exercise, Micro)>,
    /// Dollars that have to lie there at the beginning, and later.
    pub margin: Option<(Micro, Micro)>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Credit {
    /// In dollars.
    pub limit: Micro,
    /// What the borrower has promised. Only a credit line has them, and the rates.
    pub covenants: Vec<KeyToken>,
    /// For each kind of collateral, how much of its value is lent, in hundredths of a percent.
    pub advance_rates: Vec<(KeyToken, u16)>,
    /// Who may draw on it, and against which papers. A credit line has neither.
    pub drawn_by: Option<(PartyId, Vec<KeyToken>)>,
}

/// `ContractPayload`. Its variant is the kind, so none can say one thing and hold another.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Terms {
    CrudeOffer(Sale),
    TermSupply(Sale, Take),
    ProductSale(Sale, Channel),
    Nomination(Shipment),
    Exchange(Swap),
    SupplyAndOfftake(Offtake),
    Hedge(Hedge),
    CreditLine(Credit),
    LetterOfCredit(Credit),
    Guarantee(Credit),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Contract {
    pub id: ContractId,
    pub parties: Vec<(PartyId, Role)>,
    pub first_day: CivilDate,
    pub last_day: CivilDate,
    pub terms: Terms,
}

/// The sources of assays that may be looked at, and from which nothing may be fitted (RR5; FE-09, FE-23).
pub const NEVER_FITTED: [&str; 1] = ["SRC:ASY-04"];

impl Leg {
    /// Whose loss it is if the goods are lost now. Title has no say in it.
    #[must_use]
    pub fn bears_loss(&self, facts: &Facts) -> &PartyId {
        let was = |event| facts.happened.contains_key(&event);
        let arrived = was(Event::Discharge) || was(Event::Delivery);
        let passed = match &self.risk {
            Risk::At(place) if *place == self.delivery => arrived,
            // Where the journey begins. No event says that goods lie beside the ship or are with the first carrier, and when they are loaded they have been.
            Risk::At(_) | Risk::OnBoard(_) => was(Event::Loading) || arrived,
        };
        if passed { &self.to } else { &self.from }
    }

    /// Whose goods they are now.
    #[must_use]
    pub fn holds_title(&self, facts: &Facts) -> &PartyId {
        match &self.title {
            Title::KeptBy(party) => party,
            Title::With(event) if facts.happened.contains_key(event) => &self.to,
            Title::With(_) => &self.from,
        }
    }

    /// Whether a ship has to come for them, or with them.
    #[must_use]
    pub const fn by_sea(&self) -> bool {
        matches!(self.delivery, Place::Port(_))
            || matches!(self.risk, Risk::OnBoard(_) | Risk::At(Place::Port(_)))
    }
}

/// The trades for which the plan says what is usual (§29.2, G-08).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Usual {
    /// Domestic crude by pipeline.
    PipelineCrude,
    /// A cargo by sea.
    Cargo,
    /// Products at the rack or from a pipeline.
    Products,
}

impl Payment {
    /// What to assume of a contract that nobody has seen. Every one is `[U]`, nobody has verified it, and a pilot's contracts replace it. A file that leaves its payment
    /// out is refused all the same.
    #[must_use]
    pub const fn usual(trade: Usual) -> Self {
        let (due, instrument) = match trade {
            // About the 20th of the month after delivery.
            Usual::PipelineCrude => (Due::NextMonth(20), CreditInstrument::Open),
            // Against the bill of lading, before the products are sold.
            Usual::Cargo => {
                let (event, days) = (Event::Documents, 0);
                (Due::After { event, days }, CreditInstrument::LetterOfCredit)
            }
            // In 2 to 12 days, and this is the middle.
            Usual::Products => {
                let (event, days) = (Event::Delivery, 7);
                (Due::After { event, days }, CreditInstrument::Open)
            }
        };
        Self { due, instrument }
    }

    /// The day on which it is due, once what it waits for has happened. Banks may be closed on it.
    #[must_use]
    pub fn day(&self, facts: &Facts) -> Option<CivilDate> {
        match self.due {
            Due::After { event, days } => {
                let day = facts.happened.get(&event)?;
                CivilDate::from_day_number(day.day_number() + i64::from(days))
            }
            Due::NextMonth(day) => {
                let delivered = facts.happened.get(&Event::Delivery)?;
                let first = crate::price::month_later(*delivered, 1).ok()?;
                CivilDate::new(first.year(), first.month(), day).ok()
            }
        }
    }
}

/// The most that is laid out at any time, for what is paid (below nothing) and what comes in, each on its day. On one day what is paid goes first. `None` is a sum too
/// large to be counted.
#[must_use]
pub fn laid_out(flows: &[(CivilDate, Micro)]) -> Option<Micro> {
    let mut flows = flows.to_vec();
    flows.sort_unstable();
    let (mut sum, mut least) = (Micro(0), Micro(0));
    for (_, usd) in flows {
        sum = sum.checked_add(usd)?;
        least = least.min(sum);
    }
    least.0.checked_neg().map(Micro)
}

impl Terms {
    #[must_use]
    pub const fn kind(&self) -> Kind {
        match self {
            Self::CrudeOffer(_) => Kind::CrudeOffer,
            Self::TermSupply(..) => Kind::TermSupply,
            Self::ProductSale(..) => Kind::ProductSale,
            Self::Nomination(_) => Kind::Nomination,
            Self::Exchange(_) => Kind::Exchange,
            Self::SupplyAndOfftake(_) => Kind::SupplyAndOfftake,
            Self::Hedge(_) => Kind::Hedge,
            Self::CreditLine(_) => Kind::CreditLine,
            Self::LetterOfCredit(_) => Kind::LetterOfCredit,
            Self::Guarantee(_) => Kind::Guarantee,
        }
    }

    /// Every leg that has a price, in the order of the file.
    #[must_use]
    pub fn priced(&self) -> Vec<&Priced> {
        match self {
            Self::CrudeOffer(sale) | Self::TermSupply(sale, _) | Self::ProductSale(sale, _) => {
                sale.legs.iter().collect()
            }
            Self::SupplyAndOfftake(both) => both.inlet.iter().chain(&both.outlet).collect(),
            _ => Vec::new(),
        }
    }

    /// Every leg, in the order of the file. A hedge, a credit and a nomination have none.
    #[must_use]
    pub fn legs(&self) -> Vec<&Leg> {
        match self {
            Self::Exchange(swap) => swap.legs.iter().collect(),
            _ => self.priced().into_iter().map(|one| &one.leg).collect(),
        }
    }
}

impl Contract {
    /// The sources of the assays in it.
    #[must_use]
    pub fn sources(&self) -> BTreeSet<&SourceId> {
        let legs = self.terms.legs().into_iter();
        legs.filter_map(|leg| match &leg.material {
            Material::Crude { source, .. } => Some(source),
            Material::Product(_) => None,
        })
        .collect()
    }

    /// Whether anything may be fitted to what stands in it. Who shows it to somebody need not ask.
    #[must_use]
    pub fn may_be_fitted(&self) -> bool {
        let mut sources = self.sources().into_iter();
        !sources.any(|source| NEVER_FITTED.contains(&source.as_str()))
    }
}
