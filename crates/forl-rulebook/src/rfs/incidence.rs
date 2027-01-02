//! How much of the obligation's cost a product's price already holds (plan §30.4, INV-MKT-07 and (30.7)).
//!
//! A price at which gasoline is sold at home brings in some of what its RINs cost. The cost itself is an expense all the same, and all of it is taken off that price. The
//! mistake would be to add the share of the cost to a price that holds it already.

use forl_qty::{QtyError, Rational};
use forl_types::{Refusal, RegistryError};
use std::fmt;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IncidenceBasis {
    /// What the product would bring if nobody owed RINs for it.
    Base,
    /// What it brings where RINs are owed. A series of prices that were paid at home is of this kind.
    Gross,
}

/// The price of a barrel, and what it holds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ProductPrice {
    pub usd: Rational,
    pub basis: IncidenceBasis,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Incidence {
    /// The cost was to be added to a price that holds it.
    Twice,
    /// The whole cost was to be taken off a price that holds none of it.
    NotAdded,
    /// Buyers bear some of the cost between nothing and all of it, and a cost is not below nothing.
    Outside,
    Size(QtyError),
}

impl fmt::Display for Incidence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Twice => f.write_str("the price holds its share of the RIN cost already"),
            Self::NotAdded => f.write_str("the price does not hold its share of the RIN cost yet"),
            Self::Outside => f.write_str("a share is from 0 to 1, and a cost is not below 0"),
            Self::Size(why) => write!(f, "{why}"),
        }
    }
}

impl std::error::Error for Incidence {}

impl From<QtyError> for Incidence {
    fn from(why: QtyError) -> Self {
        Self::Size(why)
    }
}

impl Incidence {
    /// 803 `incidence_basis_conflict`. A number that is too large, or no share, has no code of this crate's.
    pub fn refusal(&self) -> Result<Option<Refusal>, RegistryError> {
        match self {
            Self::Twice | Self::NotAdded => {
                let subcase = Some("incidence_basis_conflict");
                Refusal::new(803, subcase, "forl-rulebook", self.to_string()).map(Some)
            }
            Self::Outside | Self::Size(_) => Ok(None),
        }
    }
}

impl ProductPrice {
    /// The price at home, if buyers bear this share of the cost: (30.7). Nobody has fitted the share yet (OPEN-MKT-09), so whoever asks names it.
    pub fn with_cost(self, share: Rational, cost: Rational) -> Result<Self, Incidence> {
        // A fraction's denominator is never below one.
        let (none, all) = (0, share.den().get());
        if share.num() < none || share.num().unsigned_abs() > all || cost.num() < none {
            return Err(Incidence::Outside);
        }
        match self.basis {
            IncidenceBasis::Gross => Err(Incidence::Twice),
            IncidenceBasis::Base => Ok(Self {
                usd: self.usd.checked_add(share.checked_mul(cost)?)?,
                basis: IncidenceBasis::Gross,
            }),
        }
    }

    /// What is left of a barrel sold at home once its RINs are paid, before every other cost.
    pub fn after_rins(self, cost: Rational) -> Result<Rational, Incidence> {
        match self.basis {
            IncidenceBasis::Base => Err(Incidence::NotAdded),
            IncidenceBasis::Gross => Ok(self.usd.checked_sub(cost)?),
        }
    }
}
