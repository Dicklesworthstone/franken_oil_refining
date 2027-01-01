//! The books of a site: every movement of oil is journaled once, its mass in whole femtograms and its money in whole minor units of one currency, cents
//! for example (BD-125, a first slice; plan sections 20.5 and 31.2).
//!
//! Nobody writes legs by hand. A [`Movement`] says what moved, and the journal makes its legs, so that mass and money add up to nothing in every entry.
//! A tank is worth its mass at its standard price, rounded down once: after any number of entries the books hold exactly that, and no rounding piles up.
//! What a movement is worth beyond or below the standard goes to a [`Cause`].
//!
//! The tank farm keeps a ledger of its own, of what moved (`forl_tankage::MovementLedger`). Both meet only in its events, one for each movement (INV-OWN-10):
//! [`Journal::follow`] books them all, each once.
#![forbid(unsafe_code)]

use forl_tankage::{
    CustodyMovementEvent, Digest32, DigestEncoder, Entry as Moved, Fields, History, HistoryEntry,
    LedgerMovementEvent, MovementId, MovementLedger, NodeRef, SimTimeNs, TankId, UnitId,
};
use std::collections::BTreeMap;

/// Femtograms in a metric ton. Standard prices are minor units for a ton.
pub const FG_PER_TON: i128 = 1_000_000_000_000_000_000_000;

/// Where mass or money stands in the books.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Account {
    /// What a tank holds, and what that is worth at the tank's standard price.
    Stock(TankId),
    /// What a unit took in less what it ran down. The rest left through a stack or with water, or it came in as air: mass without a price.
    Unit(UnitId),
    /// Mass that suppliers brought (negative) and customers took.
    Trade,
    Cash,
    /// What the tanks held and were worth when the books were opened.
    Opening,
    /// Money that was made (negative, a credit) or lost, by its cause.
    Result(Cause),
}

/// Why the site is richer or poorer than its cash and tanks were.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Cause {
    /// Paid less or more than the standard price for what came.
    Buying,
    /// Products at their standard prices less the feed at its own.
    Making,
    /// Sold above or below the standard price.
    Selling,
    /// Moved between two tanks with different standard prices.
    Regrading,
    /// Paid without any oil moving, such as catalyst that wore out.
    Spending,
    /// The cent by which a tank's worth can miss its old one when an entry is taken back between others. It is nothing again when all are.
    Rounding,
}

/// What happened. Masses are never negative; to take something back, see [`Journal::reverse`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Movement {
    /// Oil that was bought, and what was paid for it.
    Receipt {
        tank: TankId,
        mass_fg: u128,
        paid: i128,
    },
    /// Oil that a unit took from a tank.
    Charge {
        tank: TankId,
        unit: UnitId,
        mass_fg: u128,
    },
    /// Oil that a unit made and sent to a tank.
    Rundown {
        unit: UnitId,
        tank: TankId,
        mass_fg: u128,
    },
    Transfer {
        from: TankId,
        to: TankId,
        mass_fg: u128,
    },
    /// Oil that was sold, and what was paid for it.
    Lifting {
        tank: TankId,
        mass_fg: u128,
        paid: i128,
    },
    /// Money that went out while nothing moved.
    Expense { paid: i128 },
}

impl Movement {
    /// What an entry of the farm's ledger is in the books. Oil that crossed the border of the site was bought or sold, and `paid` is what was paid for it. Oil
    /// that stayed inside has no price of its own: the books value it at the standard prices of its tanks.
    pub fn of(moved: &Moved, paid: Option<i128>) -> Result<Self, LedgerError> {
        let movement = moved.movement();
        let mass_fg = movement.mass_fg;
        let crossed = matches!(moved.event(), LedgerMovementEvent::Custody(_));
        let paid = match paid {
            Some(_) if !crossed => return Err(LedgerError::Price(movement.id.clone())),
            None if crossed => return Err(LedgerError::Price(movement.id.clone())),
            paid => paid.unwrap_or(0),
        };
        Ok(match (movement.from.clone(), movement.to.clone()) {
            (NodeRef::Tank(from), NodeRef::Tank(to)) => Self::Transfer { from, to, mass_fg },
            (NodeRef::Tank(tank), NodeRef::UnitPort { unit, .. }) => Self::Charge {
                tank,
                unit,
                mass_fg,
            },
            (NodeRef::UnitPort { unit, .. }, NodeRef::Tank(tank)) => Self::Rundown {
                unit,
                tank,
                mass_fg,
            },
            (_, NodeRef::Tank(tank)) => Self::Receipt {
                tank,
                mass_fg,
                paid,
            },
            (NodeRef::Tank(tank), _) => Self::Lifting {
                tank,
                mass_fg,
                paid,
            },
            _ => return Err(LedgerError::NoTank(movement.id.clone())),
        })
    }
}

/// One side of an entry. Debits are positive in both columns.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Leg {
    pub account: Account,
    pub mass_fg: i128,
    pub minor: i128,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Entry {
    pub at: SimTimeNs,
    pub movement: Movement,
    /// The entry that this one takes back.
    pub reverses: Option<u64>,
    pub legs: Vec<Leg>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Posted {
    Now,
    /// The same movement was sent again. The books stand as they stood.
    Before,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LedgerError {
    /// The tank has no standard price, or it was named twice when the books were opened.
    Tank(TankId),
    /// The tank does not hold so much.
    Short {
        tank: TankId,
        holds_fg: i128,
        asked_fg: i128,
    },
    /// Another movement stands under this number.
    Taken(u64),
    /// Nothing stands under this number, or it was taken back already, or it takes something back itself.
    NotToReverse(u64),
    SameTank(TankId),
    /// Oil crossed the border without a price, or it stayed inside and has one.
    Price(MovementId),
    /// Oil went past the tanks, from the border to a unit for example. The books have no account for it yet.
    NoTank(MovementId),
    Overflow,
}

impl std::fmt::Display for LedgerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Tank(tank) => write!(f, "{tank} has no standard price, or two"),
            Self::Short {
                tank,
                holds_fg,
                asked_fg,
            } => write!(f, "{tank} holds {holds_fg} fg and not {asked_fg}"),
            Self::Taken(number) => write!(f, "another movement is number {number}"),
            Self::NotToReverse(number) => write!(f, "number {number} cannot be taken back"),
            Self::SameTank(tank) => write!(f, "{tank} cannot fill itself"),
            Self::Price(id) => write!(
                f,
                "movement {} has no price, or must not have one",
                id.as_str()
            ),
            Self::NoTank(id) => write!(f, "movement {} went past the tanks", id.as_str()),
            Self::Overflow => write!(f, "a sum is too large"),
        }
    }
}

impl std::error::Error for LedgerError {}

/// Mass and money of one account, or of all.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Balance {
    pub mass_fg: i128,
    pub minor: i128,
}

impl Balance {
    fn plus(self, leg: &Leg) -> Result<Self, LedgerError> {
        let add = |a: i128, b| a.checked_add(b).ok_or(LedgerError::Overflow);
        Ok(Self {
            mass_fg: add(self.mass_fg, leg.mass_fg)?,
            minor: add(self.minor, leg.minor)?,
        })
    }
}

/// The books. Entries only come and never go, and the head is a digest over what the books were opened with, all entries and their order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Journal {
    /// Minor units for a ton, by tank.
    standard: BTreeMap<TankId, i64>,
    opening: Vec<Leg>,
    entries: History<u64, Entry>,
    balances: BTreeMap<Account, Balance>,
}

fn worth(mass_fg: i128, standard: i64) -> Result<i128, LedgerError> {
    let exact = mass_fg.checked_mul(i128::from(standard));
    Ok(exact.ok_or(LedgerError::Overflow)?.div_euclid(FG_PER_TON))
}

fn signed(mass_fg: u128) -> Result<i128, LedgerError> {
    i128::try_from(mass_fg).map_err(|_| LedgerError::Overflow)
}

fn negative(minor: i128) -> Result<i128, LedgerError> {
    minor.checked_neg().ok_or(LedgerError::Overflow)
}

fn sum(minor: impl IntoIterator<Item = i128>) -> Result<i128, LedgerError> {
    let sum = minor.into_iter().try_fold(0i128, i128::checked_add);
    sum.ok_or(LedgerError::Overflow)
}

/// The legs of an entry, and one more for the money that they leave open: that was made or lost by this cause.
fn closed(mut legs: Vec<Leg>, cause: Cause) -> Result<Vec<Leg>, LedgerError> {
    let open = sum(legs.iter().map(|leg| leg.minor))?;
    if open != 0 {
        legs.push(Leg {
            account: Account::Result(cause),
            mass_fg: 0,
            minor: negative(open)?,
        });
    }
    Ok(legs)
}

/// A gain is a credit, so it is negative in the accounts of the causes.
fn earned(balances: &BTreeMap<Account, Balance>) -> Result<i128, LedgerError> {
    let results = balances.iter();
    let results = results.filter(|(account, _)| matches!(account, Account::Result(_)));
    negative(sum(results.map(|(_, balance)| balance.minor))?)
}

impl Journal {
    /// Open the books: every tank with its standard price for a ton and the mass that it holds.
    pub fn open(tanks: impl IntoIterator<Item = (TankId, i64, u128)>) -> Result<Self, LedgerError> {
        let mut books = Self {
            standard: BTreeMap::new(),
            opening: Vec::new(),
            entries: History::new("forl.ledger.entry.v1"),
            balances: BTreeMap::new(),
        };
        let mut all = Balance::default();
        for (tank, standard, holds) in tanks {
            let mass_fg = signed(holds)?;
            let leg = Leg {
                account: Account::Stock(tank.clone()),
                mass_fg,
                minor: worth(mass_fg, standard)?,
            };
            all = all.plus(&leg)?;
            books.opening.push(leg);
            if books.standard.insert(tank.clone(), standard).is_some() {
                return Err(LedgerError::Tank(tank));
            }
        }
        books.opening.sort_by(|a, b| a.account.cmp(&b.account));
        books.opening.push(Leg {
            account: Account::Opening,
            mass_fg: -all.mass_fg,
            minor: -all.minor,
        });
        books.balances = books.with(&books.opening)?;
        Ok(books)
    }

    /// The balances with these legs on top.
    fn with(&self, legs: &[Leg]) -> Result<BTreeMap<Account, Balance>, LedgerError> {
        let mut balances = self.balances.clone();
        for leg in legs {
            let balance = balances.entry(leg.account.clone()).or_default();
            *balance = balance.plus(leg)?;
        }
        Ok(balances)
    }

    pub fn balance(&self, account: &Account) -> Balance {
        self.balances.get(account).copied().unwrap_or_default()
    }

    /// Every account that an entry has touched.
    pub fn balances(&self) -> impl Iterator<Item = (&Account, &Balance)> {
        self.balances.iter()
    }

    pub fn entries(&self) -> impl Iterator<Item = (&u64, &Entry)> {
        self.entries.iter()
    }

    /// What the books were opened with: each tank, in the order of their names, and then the account that balances them.
    pub fn opening(&self) -> &[Leg] {
        &self.opening
    }

    /// A digest over the standard prices, what the tanks held at first, and every entry in its order. The legs follow from these.
    pub fn head(&self) -> Digest32 {
        let mut out = DigestEncoder::new("forl.ledger.journal.v1");
        out.field(&(self.standard.len() as u64).to_le_bytes());
        for ((tank, standard), leg) in self.standard.iter().zip(&self.opening) {
            out.field(tank.as_str().as_bytes());
            out.field(&standard.to_le_bytes());
            out.field(&leg.mass_fg.to_le_bytes());
        }
        self.entries.write(&mut out);
        out.digest()
    }

    /// What was made since the books were opened: what cash and tanks have gained.
    pub fn earned(&self) -> i128 {
        earned(&self.balances).expect("an entry with which this overflows is refused")
    }

    /// Journal a movement under a number of its own. The same movement under the same number is journaled once, however often it is sent.
    pub fn post(
        &mut self,
        number: u64,
        at: SimTimeNs,
        movement: Movement,
    ) -> Result<Posted, LedgerError> {
        if let Some(there) = self.entries.get(&number) {
            let same = there.at == at && there.movement == movement && there.reverses.is_none();
            return if same {
                Ok(Posted::Before)
            } else {
                Err(LedgerError::Taken(number))
            };
        }
        let legs = self.legs(&movement)?;
        let entry = Entry {
            at,
            movement,
            reverses: None,
            legs,
        };
        self.enter(number, entry)
    }

    /// Journal all that the farm's ledger holds, each movement under its place there, counted from one. What stands in the books already is not journaled
    /// again, so this may be called at every closing. `paid` says what was paid for so much oil that crossed the border. Gives the number of new entries. If one
    /// is refused, none is journaled. Payments without oil beside these take their numbers from the other end, `u64::MAX` and down.
    pub fn follow(
        &mut self,
        moves: &MovementLedger,
        paid: impl Fn(&CustodyMovementEvent, u128) -> Option<i128>,
    ) -> Result<u64, LedgerError> {
        let mut books = self.clone();
        let mut new = 0;
        for (number, moved) in (1..).zip(moves.entries()) {
            let movement = moved.movement();
            let paid = match moved.event() {
                LedgerMovementEvent::Custody(event) => paid(event, movement.mass_fg),
                LedgerMovementEvent::Internal(_) => None,
            };
            let posted = books.post(number, movement.at, Movement::of(moved, paid)?)?;
            new += u64::from(posted == Posted::Now);
        }
        *self = books;
        Ok(new)
    }

    /// Take an entry back with one of the opposite sign. Both stay in the books.
    pub fn reverse(
        &mut self,
        number: u64,
        at: SimTimeNs,
        reverses: u64,
    ) -> Result<Posted, LedgerError> {
        if let Some(there) = self.entries.get(&number) {
            return if there.at == at && there.reverses == Some(reverses) {
                Ok(Posted::Before)
            } else {
                Err(LedgerError::Taken(number))
            };
        }
        let wrong = LedgerError::NotToReverse(reverses);
        let first = self.entries.get(&reverses).ok_or(wrong.clone())?;
        let taken_back = |entry: &Entry| entry.reverses == Some(reverses);
        if first.reverses.is_some() || self.entries.values().any(taken_back) {
            return Err(wrong);
        }
        // Every leg the other way round. Only a tank is not worth the old cent again, if something else moved in it since.
        let legs = first.legs.iter().map(|leg| match &leg.account {
            Account::Stock(tank) => self.stock(tank, -leg.mass_fg),
            account => Ok(Leg {
                account: account.clone(),
                mass_fg: -leg.mass_fg,
                minor: negative(leg.minor)?,
            }),
        });
        let legs = closed(legs.collect::<Result<_, _>>()?, Cause::Rounding)?;
        let entry = Entry {
            at,
            movement: first.movement.clone(),
            reverses: Some(reverses),
            legs,
        };
        self.enter(number, entry)
    }

    fn enter(&mut self, number: u64, entry: Entry) -> Result<Posted, LedgerError> {
        let balances = self.with(&entry.legs)?;
        earned(&balances)?;
        self.balances = balances;
        self.entries.insert(number, entry);
        Ok(Posted::Now)
    }

    /// `mass_fg` more in a tank, or less. The books of the tank stay at its mass times its price, rounded down once.
    fn stock(&self, tank: &TankId, mass_fg: i128) -> Result<Leg, LedgerError> {
        let standard = self.standard.get(tank);
        let standard = *standard.ok_or_else(|| LedgerError::Tank(tank.clone()))?;
        let account = Account::Stock(tank.clone());
        let before = self.balance(&account);
        let after = before.mass_fg.checked_add(mass_fg);
        let after = after.ok_or(LedgerError::Overflow)?;
        if after < 0 {
            return Err(LedgerError::Short {
                tank: tank.clone(),
                holds_fg: before.mass_fg,
                asked_fg: -mass_fg,
            });
        }
        Ok(Leg {
            account,
            mass_fg,
            minor: worth(after, standard)? - before.minor,
        })
    }

    fn legs(&self, movement: &Movement) -> Result<Vec<Leg>, LedgerError> {
        let leg = |account, mass_fg, minor| Leg {
            account,
            mass_fg,
            minor,
        };
        let (legs, cause) = match movement {
            Movement::Receipt {
                tank,
                mass_fg,
                paid,
            } => {
                let mass = signed(*mass_fg)?;
                let stock = self.stock(tank, mass)?;
                let legs = vec![
                    stock,
                    leg(Account::Trade, -mass, 0),
                    leg(Account::Cash, 0, negative(*paid)?),
                ];
                (legs, Cause::Buying)
            }
            Movement::Lifting {
                tank,
                mass_fg,
                paid,
            } => {
                let mass = signed(*mass_fg)?;
                let stock = self.stock(tank, -mass)?;
                let legs = vec![
                    stock,
                    leg(Account::Trade, mass, 0),
                    leg(Account::Cash, 0, *paid),
                ];
                (legs, Cause::Selling)
            }
            Movement::Charge {
                tank,
                unit,
                mass_fg,
            } => {
                let mass = signed(*mass_fg)?;
                let stock = self.stock(tank, -mass)?;
                (
                    vec![stock, leg(Account::Unit(unit.clone()), mass, 0)],
                    Cause::Making,
                )
            }
            Movement::Rundown {
                unit,
                tank,
                mass_fg,
            } => {
                let mass = signed(*mass_fg)?;
                let stock = self.stock(tank, mass)?;
                (
                    vec![stock, leg(Account::Unit(unit.clone()), -mass, 0)],
                    Cause::Making,
                )
            }
            Movement::Transfer { from, to, mass_fg } => {
                if from == to {
                    return Err(LedgerError::SameTank(from.clone()));
                }
                let mass = signed(*mass_fg)?;
                (
                    vec![self.stock(from, -mass)?, self.stock(to, mass)?],
                    Cause::Regrading,
                )
            }
            Movement::Expense { paid } => (
                vec![leg(Account::Cash, 0, negative(*paid)?)],
                Cause::Spending,
            ),
        };
        closed(legs, cause)
    }
}

/// The number of a kind and the names that belong to it, so that two different records never write the same bytes.
fn write(out: &mut impl Fields, kind: u8, names: [&str; 2], mass_fg: u128, paid: i128) {
    out.field(&[kind]);
    for name in names {
        out.field(name.as_bytes());
    }
    out.field(&mass_fg.to_le_bytes());
    out.field(&paid.to_le_bytes());
}

impl HistoryEntry for Entry {
    /// The legs follow from the movements and the opening, so they stay out.
    fn write(&self, out: &mut impl Fields) {
        out.field(&self.at.0.to_le_bytes());
        out.field(&[u8::from(self.reverses.is_some())]);
        out.field(&self.reverses.unwrap_or(0).to_le_bytes());
        match &self.movement {
            Movement::Receipt {
                tank,
                mass_fg,
                paid,
            } => write(out, 0, [tank.as_str(), ""], *mass_fg, *paid),
            Movement::Charge {
                tank,
                unit,
                mass_fg,
            } => write(out, 1, [tank.as_str(), unit.as_str()], *mass_fg, 0),
            Movement::Rundown {
                unit,
                tank,
                mass_fg,
            } => write(out, 2, [unit.as_str(), tank.as_str()], *mass_fg, 0),
            Movement::Transfer { from, to, mass_fg } => {
                write(out, 3, [from.as_str(), to.as_str()], *mass_fg, 0)
            }
            Movement::Lifting {
                tank,
                mass_fg,
                paid,
            } => write(out, 4, [tank.as_str(), ""], *mass_fg, *paid),
            Movement::Expense { paid } => write(out, 5, ["", ""], 0, *paid),
        }
    }
}
