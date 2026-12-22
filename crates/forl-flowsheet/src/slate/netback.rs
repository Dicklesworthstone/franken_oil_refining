//! Forward product netbacks (§29.3, equation 29.1) for one processing window.
//!
//! All sale terms are signed microUSD/kg. The caller supplies destination
//! prices and already evaluated costs on that mass basis. Curve and edition
//! pins declare the applicable data, with no implicit calendar, assumed
//! regulatory rates, or independent verification of their legal applicability.
//! Spot sensitivities stay outside the forward deck.

use super::valuation::PriceDeck;
use crate::network::{Digest32, Encoder, SimTimeNs};

/// Decision time and half-open processing interval on one simulation axis.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Window {
    pub as_of: SimTimeNs,
    pub start: SimTimeNs,
    pub end: SimTimeNs,
}

/// A forward strip for this interval or the edition set valid throughout it.
/// The curve source pins destination series, incidence bases and input prices.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Vintage {
    pub source: Digest32,
    pub known_at: SimTimeNs,
    pub start: SimTimeNs,
    pub end: SimTimeNs,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Channel {
    Export,
    NonObligated,
    /// Obligated domestic sale. Includes BOB delivered to another blender.
    Domestic {
        rvo: i128,
    },
    /// Domestic own-terminal blending. Seller owns the ethanol and retains
    /// the separated RINs. The finished E10 price series excludes those RINs.
    /// Supply the RVO cost on the obligated petroleum fraction only.
    OwnRackE10Stripped {
        rvo: i128,
        rinsep: i128,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Sale {
    /// Destination and its price series with the declared incidence basis.
    pub destination: Digest32,
    pub channel: Channel,
    pub forward: i128,
    pub linehaul: i128,
    pub terminal: i128,
    pub loss: i128,
    pub quality: i128,
    /// Payment terms and counterparty risk.
    pub credit: i128,
    /// Aggregate destination program costs, including LCFS/CFR, excluding RFS.
    pub programs: i128,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Sales {
    pub treated_oil: Sale,
    pub downgraded_oil: Sale,
    pub recovered_sulfur: Sale,
    pub untreated_residue: Sale,
    pub coke: Sale,
    pub gas: Sale,
    pub naphtha: Sale,
    pub gas_oil: Sale,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NetbackError {
    InvalidWindow,
    MissingSource,
    FutureVintage,
    CurveMismatch,
    EditionGap,
    InvalidChannel,
    Overflow,
}

/// A single validated quote for all sales and both resource purchases.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Netbacks {
    window: Window,
    curve: Vintage,
    editions: Vintage,
    sales: Sales,
    deck: PriceDeck,
    digest: Digest32,
}

impl Sale {
    fn evaluate(self, bytes: &mut Encoder, fuel: bool) -> Result<i128, NetbackError> {
        use NetbackError::*;
        if self.destination == Digest32::from_bytes([0; 32]) {
            return Err(MissingSource);
        }
        let (tag, rvo, rinsep) = match self.channel {
            Channel::Export => (0, 0, 0),
            Channel::NonObligated => (1, 0, 0),
            Channel::Domestic { rvo } if fuel => (2, rvo, 0),
            Channel::OwnRackE10Stripped { rvo, rinsep } if fuel => (3, rvo, rinsep),
            _ => return Err(InvalidChannel),
        };
        bytes.field(self.destination.as_bytes());
        bytes.field(&[tag]);
        bytes.field(&self.forward.to_le_bytes());
        let mut net = self.forward;
        for charge in [
            self.linehaul,
            self.terminal,
            self.loss,
            self.quality,
            self.credit,
            rvo,
            self.programs,
        ] {
            bytes.field(&charge.to_le_bytes());
            net = net.checked_sub(charge).ok_or(Overflow)?;
        }
        bytes.field(&rinsep.to_le_bytes());
        net.checked_add(rinsep).ok_or(Overflow)
    }
}

impl Netbacks {
    /// Hydrogen and active amine are signed microUSD/mol on the same curve.
    pub fn new(
        window: Window,
        curve: Vintage,
        editions: Vintage,
        sales: Sales,
        hydrogen: i128,
        amine: i128,
    ) -> Result<Self, NetbackError> {
        use NetbackError::*;
        if window.as_of > window.start || window.start >= window.end {
            return Err(InvalidWindow);
        }
        let mut bytes = Encoder::new();
        for t in [window.as_of, window.start, window.end] {
            bytes.field(&t.0.to_le_bytes());
        }
        for vintage in [curve, editions] {
            if vintage.source == Digest32::from_bytes([0; 32]) {
                return Err(MissingSource);
            }
            if vintage.known_at > window.as_of {
                return Err(FutureVintage);
            }
            bytes.field(vintage.source.as_bytes());
            for t in [vintage.known_at, vintage.start, vintage.end] {
                bytes.field(&t.0.to_le_bytes());
            }
        }
        if (curve.start, curve.end) != (window.start, window.end) {
            return Err(CurveMismatch);
        }
        if editions.start > window.start || editions.end < window.end {
            return Err(EditionGap);
        }
        let deck = PriceDeck {
            treated_oil: sales.treated_oil.evaluate(&mut bytes, true)?,
            downgraded_oil: sales.downgraded_oil.evaluate(&mut bytes, true)?,
            recovered_sulfur: sales.recovered_sulfur.evaluate(&mut bytes, false)?,
            untreated_residue: sales.untreated_residue.evaluate(&mut bytes, false)?,
            coke: sales.coke.evaluate(&mut bytes, false)?,
            gas: sales.gas.evaluate(&mut bytes, false)?,
            naphtha: sales.naphtha.evaluate(&mut bytes, false)?,
            gas_oil: sales.gas_oil.evaluate(&mut bytes, true)?,
            hydrogen,
            amine,
        };
        bytes.field(deck.digest().as_bytes());
        let digest = Digest32::of("forl.slate.forward-netbacks.v1", &bytes.into_bytes());
        Ok(Self {
            window,
            curve,
            editions,
            sales,
            deck,
            digest,
        })
    }

    pub fn window(&self) -> Window {
        self.window
    }
    pub fn curve(&self) -> Vintage {
        self.curve
    }
    pub fn editions(&self) -> Vintage {
        self.editions
    }
    pub fn sales(&self) -> &Sales {
        &self.sales
    }
    pub fn deck(&self) -> PriceDeck {
        self.deck
    }

    /// Use this as the route book's price identity. Equal net unit prices
    /// from different curves, editions or cost components stay distinct.
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(label: &[u8]) -> Digest32 {
        Digest32::of("forl.test.forward", label)
    }

    fn fixture() -> (Window, Vintage, Vintage, Sales) {
        let window = Window {
            as_of: SimTimeNs(5),
            start: SimTimeNs(8),
            end: SimTimeNs(12),
        };
        let curve = Vintage {
            source: id(b"strip"),
            known_at: window.as_of,
            start: window.start,
            end: window.end,
        };
        let rules = Vintage {
            source: id(b"rules"),
            start: SimTimeNs(1),
            ..curve
        };
        let sale = |forward| Sale {
            destination: id(b"local"),
            channel: Channel::NonObligated,
            forward,
            linehaul: 11,
            terminal: 7,
            loss: 5,
            quality: -3,
            credit: 2,
            programs: 9,
        };
        let sales = Sales {
            treated_oil: Sale {
                channel: Channel::Domestic { rvo: 80 },
                ..sale(1_000)
            },
            downgraded_oil: Sale {
                destination: id(b"foreign"),
                channel: Channel::Export,
                ..sale(950)
            },
            recovered_sulfur: sale(90),
            untreated_residue: sale(550),
            coke: sale(-50),
            gas: sale(260),
            naphtha: sale(560),
            gas_oil: sale(700),
        };
        (window, curve, rules, sales)
    }

    #[test]
    fn domestic_obligation_reverses_the_gross_ranking_and_retained_rins_post_once() {
        let (w, c, e, mut sales) = fixture();
        let net = Netbacks::new(w, c, e, sales, -3, 6).unwrap();
        assert!(sales.treated_oil.forward > sales.downgraded_oil.forward);
        assert_eq!(
            net.deck(),
            PriceDeck {
                treated_oil: 889,
                downgraded_oil: 919,
                recovered_sulfur: 59,
                untreated_residue: 519,
                coke: -81,
                gas: 229,
                naphtha: 529,
                gas_oil: 669,
                hydrogen: -3,
                amine: 6,
            }
        );
        sales.treated_oil.destination = id(b"finished-e10-stripped");
        sales.treated_oil.channel = Channel::OwnRackE10Stripped {
            rvo: 72,
            rinsep: 40,
        };
        let own = Netbacks::new(w, c, e, sales, -3, 6).unwrap();
        assert_eq!(own.deck().treated_oil, 937);
        sales.naphtha.channel = Channel::Domestic { rvo: 80 };
        assert_eq!(
            Netbacks::new(w, c, e, sales, -3, 6),
            Err(NetbackError::InvalidChannel)
        );
    }

    #[test]
    fn equal_prices_keep_their_curve_edition_and_component_identities() {
        let (w, c, e, mut sales) = fixture();
        let base = Netbacks::new(w, c, e, sales, 0, 0).unwrap();
        let curve = Vintage {
            source: id(b"reissued"),
            ..c
        };
        let rules = Vintage {
            source: id(b"amended"),
            ..e
        };
        let mut shifted = sales;
        shifted.gas_oil.terminal += 1;
        shifted.gas_oil.linehaul -= 1;
        let original = sales;
        sales.gas.destination = id(b"other");
        for (curve, rules, sales) in [
            (curve, e, original),
            (c, rules, original),
            (c, e, shifted),
            (c, e, sales),
        ] {
            let next = Netbacks::new(w, curve, rules, sales, 0, 0).unwrap();
            assert_eq!(next.deck(), base.deck());
            assert_ne!(next.digest(), base.digest());
        }
    }

    #[test]
    fn unknown_vintages_partial_coverage_and_overflow_refuse() {
        use NetbackError::*;
        let (w, c, e, mut s) = fixture();
        let later = SimTimeNs(6);
        for (curve, rules, reason) in [
            (
                Vintage {
                    known_at: later,
                    ..c
                },
                e,
                FutureVintage,
            ),
            (
                c,
                Vintage {
                    known_at: later,
                    ..e
                },
                FutureVintage,
            ),
            (
                Vintage {
                    end: SimTimeNs(13),
                    ..c
                },
                e,
                CurveMismatch,
            ),
            (
                c,
                Vintage {
                    start: SimTimeNs(9),
                    ..e
                },
                EditionGap,
            ),
            (
                c,
                Vintage {
                    end: SimTimeNs(11),
                    ..e
                },
                EditionGap,
            ),
            (
                c,
                Vintage {
                    source: Digest32::from_bytes([0; 32]),
                    ..e
                },
                MissingSource,
            ),
        ] {
            assert_eq!(Netbacks::new(w, curve, rules, s, 0, 0), Err(reason));
        }
        let empty = Window { end: w.start, ..w };
        assert_eq!(Netbacks::new(empty, c, e, s, 0, 0), Err(InvalidWindow));
        s.coke.forward = i128::MIN;
        assert_eq!(Netbacks::new(w, c, e, s, 0, 0), Err(Overflow));
    }
}
