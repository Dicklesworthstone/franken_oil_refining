//! Standing orders in the refinery's month, so that a player need not come back every morning (RC-56).
//!
//! A player leaves a few rules, such as "sell all the diesel that the jetty takes if its price is at least 730", and sleeps for some mornings. The gym's
//! own orders carry them (`forl_world::orders`): on each morning, at that morning's prices, the first rule that fits sells. The orders end when the player is
//! back. That is on the morning that it named, or sooner, when a price or a tank reaches what it wanted to be woken for.
//!
//! The refinery keeps its setting while the player sleeps. A month in which nobody leaves an order is not touched by any of this.

use super::hours::Works;
use super::managers::Morning;
use super::outside::quoted;
use super::plant::{CRUDE, DAY_NS, FG_PER_TON, STOCKS, clock, jetty_fg, level, manager, price};
use forl_flowsheet::network::{Digest32, SimTimeNs};
use forl_gym_contract::canon::Opaque;
use forl_gym_contract::observation_types::{ChannelId, Rational, SimDurationNs};
use forl_gym_contract::policy::{
    ActionKind, Band, BoundedAction, ChannelDomain, CmpOp, Comparison, EnvelopeRef, Guard,
    GuardAction, IrCost, OrderScope, PolicyIr, SafeFallbackRef, StandingOrder, StandingOrderOp,
};
use forl_gym_contract::{ActuatorRef, ChannelRef, SeriesId, StandingOrderId, WakeTrigger};
use forl_world::commands::CommandScope;
use forl_world::decisions::ResourceClaim;
use forl_world::orders::ScopeDefinition;
use forl_world::provisional::ScopePlan;

/// What a rule can read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gauge {
    /// Cents for a ton.
    Price,
    /// Kilograms.
    Tank,
}

/// That a price or a tank stands at so much, or beyond it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct When {
    pub gauge: Gauge,
    pub stock: usize,
    pub at_least: bool,
    pub number: i128,
}

impl When {
    pub fn holds(&self, seen: &Morning) -> bool {
        let reads = match self.gauge {
            Gauge::Price => seen.prices[self.stock],
            Gauge::Tank => seen.tanks[self.stock],
        };
        match self.at_least {
            true => reads >= self.number,
            false => reads <= self.number,
        }
    }

    fn channel(&self) -> ChannelId {
        match self.gauge {
            Gauge::Price => price(self.stock),
            Gauge::Tank => level(self.stock),
        }
    }

    fn bound(&self) -> (CmpOp, Rational) {
        let op = if self.at_least { CmpOp::Ge } else { CmpOp::Le };
        (op, Rational::from_int(self.number))
    }
}

/// Whole dollars for a ton, or whole tons.
impl std::fmt::Display for When {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (gauge, unit) = match self.gauge {
            Gauge::Price => ("price", 100),
            Gauge::Tank => ("tank", 1000),
        };
        let sign = if self.at_least { ">=" } else { "<=" };
        write!(
            out,
            "{} {gauge} {sign} {}",
            STOCKS[self.stock].name,
            self.number / unit
        )
    }
}

/// Sell this much of a product in the morning, if all of this holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    /// Tenths of what the jetty loads in a day. None at all is a rule too: it keeps the later ones from selling.
    pub tenths: u8,
    pub when: Vec<When>,
}

impl std::fmt::Display for Rule {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(out, "{}%", 10 * u32::from(self.tenths))?;
        for (k, when) in self.when.iter().enumerate() {
            write!(out, " {} {when}", if k == 0 { "if" } else { "and" })?;
        }
        Ok(())
    }
}

/// All that a player leaves behind.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Orders {
    /// The rules for each stock. The first that fits is the only one that counts.
    pub rules: [Vec<Rule>; STOCKS.len()],
    /// Any of these ends the sleep.
    pub wakes: Vec<When>,
}

/// A sleep from this morning on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rest {
    /// It is back on the so-manieth morning after this one. One is an ordinary day.
    pub mornings: usize,
    pub orders: Orders,
}

pub const MOST_RULES: usize = 8;
pub const MOST_CONDITIONS: usize = 4;
pub const MOST_WAKES: usize = 16;

fn load(stock: usize, tons: u32) -> BoundedAction {
    BoundedAction {
        kind: ActionKind::Setpoint,
        actuator: actuator(stock),
        body: Opaque {
            schema: "forl.refinery-month.load".into(),
            version: 1,
            bytes: [&[stock as u8][..], &tons.to_le_bytes()].concat(),
        },
    }
}

fn actuator(stock: usize) -> ActuatorRef {
    ActuatorRef::parse(&format!("jetty-{}", STOCKS[stock].name)).unwrap()
}

/// The stock and the tons of a load.
pub fn loaded(action: &BoundedAction) -> Option<(u8, u32)> {
    let [stock, tons @ ..] = &action.body.bytes[..] else {
        return None;
    };
    Some((*stock, u32::from_le_bytes(tons.try_into().ok()?)))
}

fn tons(works: &Works, stock: usize, tenths: u8) -> u32 {
    let most = jetty_fg(works, stock) / FG_PER_TON as u128;
    u32::try_from(most * u128::from(tenths) / 10).expect("a load of a jetty")
}

fn scope(stock: usize) -> OrderScope {
    let name = STOCKS[stock].name.as_bytes();
    OrderScope(Digest32::of("forl.refinery-month.order-scope.v1", name))
}
fn limits() -> EnvelopeRef {
    let words = b"what-the-jetty-loads-in-a-day";
    EnvelopeRef(Digest32::of("forl.refinery-month.envelope.v1", words))
}
fn fallback() -> SafeFallbackRef {
    SafeFallbackRef(Digest32::of(
        "forl.refinery-month.fallback.v1",
        b"sell-nothing",
    ))
}
fn channel(id: &ChannelId) -> ChannelRef {
    ChannelRef::parse(id.as_str()).unwrap()
}

/// For each product the orders that may stand: loads in tenths of the jetty's day, on what the prices and the tanks say, once a morning.
pub fn scopes(works: &Works) -> Vec<ScopePlan> {
    // Far beyond any price and any tank, and still a number that a rule can be checked against.
    let gauge = ChannelDomain {
        lo: Some(Rational::from_int(0)),
        hi: Some(Rational::from_int(10_000_000_000_000)),
        integer: true,
        max_age_ns: DAY_NS as u64,
    };
    let channels = (0..STOCKS.len()).flat_map(|stock| [price(stock), level(stock)]);
    let domains: std::collections::BTreeMap<_, _> =
        channels.map(|id| (channel(&id), gauge.clone())).collect();
    (1..STOCKS.len())
        .map(|stock| ScopePlan {
            clock: clock("day", 24),
            scope: CommandScope {
                definition: ScopeDefinition {
                    scope: scope(stock),
                    seats: [manager()].into(),
                    domains: domains.clone(),
                    actions: (0..=10)
                        .map(|tenths| load(stock, tons(works, stock, tenths)))
                        .collect(),
                    limits: limits(),
                    fallback: fallback(),
                    fallback_action: load(stock, 0),
                    reference_action: load(stock, 0),
                    critical: Vec::new(),
                },
                // To leave an order takes nothing from the tank, so a sale of the same morning does not stand in its way.
                claims: vec![ResourceClaim::named("order", STOCKS[stock].name)],
            },
        })
        .collect()
}

impl Orders {
    /// What the manager tells the gym on the morning of `today` so that these orders stand until the morning of `back`. `standing` are the orders that stand
    /// now, and afterwards those that will.
    pub fn operations(
        &self,
        works: &Works,
        [today, back]: [usize; 2],
        standing: &mut Vec<(usize, StandingOrderId)>,
    ) -> Vec<StandingOrderOp> {
        let before = std::mem::take(standing);
        let mut operations = Vec::new();
        // The runtime hangs what wakes the player on an order. The first product's carries it, with rules of its own or without.
        let mut wakes = Some(&self.wakes).filter(|wakes| !wakes.is_empty());
        for stock in 1..STOCKS.len() {
            let old = before.iter().find(|(place, _)| *place == stock);
            let wanted = back > today + 1 && !(self.rules[stock].is_empty() && wakes.is_none());
            if !wanted {
                operations.extend(old.map(|(_, id)| StandingOrderOp::Revoke {
                    id: id.clone(),
                    reason: "the manager is back".into(),
                }));
                continue;
            }
            let wakes = wakes.take().map_or(&[][..], |wakes| wakes);
            let next = self.order(works, stock, [today, back], wakes);
            standing.push((stock, next.id.clone()));
            operations.push(match old {
                None => StandingOrderOp::Install(next),
                Some((_, id)) => StandingOrderOp::Replace {
                    supersedes: id.clone(),
                    next,
                },
            });
        }
        operations
    }

    fn order(
        &self,
        works: &Works,
        stock: usize,
        [today, back]: [usize; 2],
        wakes: &[When],
    ) -> StandingOrder {
        let id = StandingOrderId::parse(&format!("{}-{today}", STOCKS[stock].name)).unwrap();
        let mut inputs: Vec<_> = self.rules[stock]
            .iter()
            .flat_map(|rule| &rule.when)
            .map(|when| channel(&when.channel()))
            .collect();
        inputs.sort();
        inputs.dedup();
        let rules = self.rules[stock].iter().map(|rule| GuardAction {
            guard: Guard {
                comparisons: rule
                    .when
                    .iter()
                    .map(|when| {
                        let (op, rhs) = when.bound();
                        Comparison {
                            terms: vec![(channel(&when.channel()), Rational::from_int(1))],
                            op,
                            rhs,
                        }
                    })
                    .collect(),
            },
            action: load(stock, tons(works, stock, rule.tenths)),
        });
        let back_again = WakeTrigger::OrderExpiring { order: id.clone() };
        let sooner = wakes.iter().map(|when| WakeTrigger::MarketBand {
            series: SeriesId::parse(when.channel().as_str()).unwrap(),
            band: Band {
                bounds: vec![when.bound()],
            },
        });
        StandingOrder {
            seat: manager(),
            scope: scope(stock),
            rule: PolicyIr {
                inputs,
                outputs: vec![actuator(stock)],
                rules: rules.collect(),
                counters: Vec::new(),
            },
            limits: limits(),
            escalate_when: [back_again].into_iter().chain(sooner).collect(),
            critical: Vec::new(),
            expires: SimTimeNs(back as i64 * DAY_NS),
            renew_lead_ns: SimDurationNs(0),
            fallback: fallback(),
            cost_bound: IrCost(256),
            id,
        }
    }
}

/// What happened since a player last looked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Slept {
    /// Mornings since then, if it had gone to sleep for more than one. Else none.
    pub mornings: Option<usize>,
    /// Which of its conditions woke it. None, if it is back when it said.
    pub woken: Vec<When>,
    /// What its orders sold since then, fg.
    pub sold: [u128; STOCKS.len()],
    /// The part of that which they sold this morning, before it looked.
    pub today: [u128; STOCKS.len()],
}

/// Between two looks.
#[derive(Clone, Debug, Default)]
pub struct Nap {
    /// The morning of the last look and the one on which the player is back.
    pub looked: usize,
    pub back: usize,
    /// Hours that the refinery ran on the days that it slept through.
    pub ran: i128,
    pub wakes: Vec<When>,
    pub standing: Vec<(usize, StandingOrderId)>,
}

/// What a line about orders came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Word {
    /// It is put down, and this is what the player hears.
    Noted(String),
    /// The player rests for so many mornings.
    Sleep(usize),
}

/// All rules for a product, or all that wakes a player, as a line.
fn listed(what: &str, all: &[impl std::fmt::Display]) -> Word {
    let each = all.iter().map(|one| quoted(&one.to_string()));
    let all = each.collect::<Vec<_>>().join(",");
    Word::Noted(format!("{{{}:[{all}]}}", quoted(what)))
}

fn stock(name: &str) -> Result<usize, String> {
    let place = STOCKS.iter().position(|stock| stock.name == name);
    place.ok_or_else(|| format!("no tank is called {name}"))
}

/// `price >= 730`, or `diesel price >= 730` for another product than `own`.
fn when(words: &[&str], own: Option<usize>) -> Result<When, String> {
    let (stock, words) = match (words, own) {
        ([name, gauge @ ..], _) if gauge.len() == 3 => (stock(name)?, gauge),
        (words, Some(own)) => (own, words),
        _ => return Err("say which: wake if diesel price >= 800".into()),
    };
    let [gauge, sign, number] = words else {
        return Err("a condition is like price >= 730 or tank <= 900".into());
    };
    let (gauge, unit) = match *gauge {
        "price" => (Gauge::Price, 100),
        "tank" => (Gauge::Tank, 1000),
        other => return Err(format!("{other}: price or tank")),
    };
    let at_least = match *sign {
        ">=" => true,
        "<=" => false,
        other => return Err(format!("{other}: >= or <=")),
    };
    let whole = number.parse::<u32>();
    let whole = whole.map_err(|_| format!("{number}: whole dollars for a ton, or whole tons"))?;
    Ok(When {
        gauge,
        stock,
        at_least,
        number: i128::from(whole) * unit,
    })
}

/// A share of what the jetty loads in a day, and `if` with conditions or nothing more.
fn rule(stock: usize, share: &str, rest: &[&str]) -> Result<Rule, String> {
    let percent = share.trim_end_matches('%').parse::<u8>();
    let tenths = match percent {
        Ok(percent) if percent <= 100 && percent.is_multiple_of(10) => percent / 10,
        _ => return Err(format!("{share}: 0%, 10%, 20% and so on to 100%")),
    };
    let when = match rest {
        [] => Vec::new(),
        ["if", conditions @ ..] => conditions
            .split(|word| *word == "and")
            .map(|words| when(words, Some(stock)))
            .collect::<Result<Vec<_>, _>>()?,
        _ => return Err("a rule is like order diesel 100% if price >= 730".into()),
    };
    if when.len() > MOST_CONDITIONS {
        return Err(format!("at most {MOST_CONDITIONS} conditions in a line"));
    }
    Ok(Rule { tenths, when })
}

impl Orders {
    /// Puts a line down, if it is one about orders.
    pub fn hears(&mut self, line: &str) -> Option<Result<Word, String>> {
        let words: Vec<_> = line.split_whitespace().collect();
        let (first, rest) = words.split_first()?;
        Some(match (*first, rest) {
            ("order", [name, share, rest @ ..]) => self.sells(name, share, rest),
            ("order", _) => Err("a rule is like order diesel 100% if price >= 730".into()),
            ("wake", ["if", condition @ ..]) => self.minds(condition),
            ("wake", _) => Err("say what for: wake if diesel price >= 800".into()),
            ("forget", []) => {
                *self = Self::default();
                Ok(Word::Noted("{\"orders\":[],\"wake\":[]}".into()))
            }
            ("sleep", [mornings]) => match mornings.parse() {
                Ok(mornings @ 1..=366) => Ok(Word::Sleep(mornings)),
                _ => Err(format!("{mornings}: so many mornings, as in sleep 5")),
            },
            ("sleep", _) => Err("say how long: sleep 5".into()),
            _ => return None,
        })
    }

    fn sells(&mut self, name: &str, share: &str, rest: &[&str]) -> Result<Word, String> {
        let place = stock(name)?;
        if place == CRUDE {
            return Err("nobody sells crude".into());
        }
        let next = rule(place, share, rest)?;
        let rules = &mut self.rules[place];
        if rules.len() == MOST_RULES {
            return Err(format!("at most {MOST_RULES} lines for a product"));
        }
        rules.push(next);
        Ok(listed(name, rules))
    }

    fn minds(&mut self, condition: &[&str]) -> Result<Word, String> {
        let next = when(condition, None)?;
        if self.wakes.len() == MOST_WAKES {
            return Err(format!("at most {MOST_WAKES} lines that wake you"));
        }
        self.wakes.push(next);
        Ok(listed("wake", &self.wakes))
    }
}

/// What a player has to know about them.
pub fn rules() -> String {
    format!(
        "\
You need not come back every morning. These lines are for a manager who sleeps:

  order diesel 100% if price >= 730      sell so much of what the jetty takes in a day, in steps of 10%, on each morning that this holds
  order diesel 50% if tank >= 9000       the first line for a product that fits is the one that counts, so their order matters. Up to {MOST_RULES} for a product
  order kerosene 60% if price >= 750 and diesel price <= 700     another product's price or tank, or crude's, can be a condition too. Up to {MOST_CONDITIONS} in a line
  wake if diesel price >= 800            come back on the first morning on which this holds. Up to {MOST_WAKES} such lines, and any of them wakes you
  forget                                 no orders and no such lines any more
  sleep 7                                like done, but you come back seven mornings later, or sooner if something wakes you

Prices are whole dollars for a ton and tanks whole tons. Your orders sell while you sleep, each morning at its own prices, and stop when you are back. Also on the
morning on which something wakes you they have sold already. You keep them for your next sleep until you forget them. The refinery runs on as you set it. When you are back,
the morning's line also says for how many mornings you slept, what woke you, and what your orders sold; tank_tons is what is left. Something refused wakes you too.",
    )
}
