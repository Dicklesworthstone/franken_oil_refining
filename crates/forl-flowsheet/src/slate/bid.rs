//! Incremental cargo value and resolving offers (§15.8, synthetic inputs).
//!
//! Supply paired period objectives in microUSD, with the candidate invoice
//! zero and the same commitments, delivery point and processing window. The
//! incremental solve already accounts for displacement of other throughput.
//! Freight and risk here are additional whole-parcel costs outside that solve.
//! The caller screens feasibility and supplies the complete set of alternatives.
//! This module performs arithmetic only and cannot certify a solve or a market.

use std::cmp::Ordering;

const MICRO: i128 = 1_000_000;
pub const DELTA_MICRO_USD_PER_BBL: i128 = 250_000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Freight {
    /// The quoted price already includes delivery.
    Delivered,
    Fob {
        cost_micro_usd: i128,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Terms {
    pub quantity_micro_bbl: i128,
    pub quote_micro_usd_per_bbl: i128,
    pub freight: Freight,
    pub risk_micro_usd: i128,
    pub tick_micro_usd_per_bbl: i128,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BidError {
    InvalidTerms,
    ReversedBounds,
    Overflow,
}

/// Exact signed microUSD/bbl, always reduced with positive denominator.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rate {
    numerator: i128,
    denominator: i128,
}

fn gcd(n: i128, d: i128) -> i128 {
    let (mut a, mut b) = (d, n.rem_euclid(d));
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl Rate {
    const ZERO: Self = Self {
        numerator: 0,
        denominator: 1,
    };

    fn per_barrel(total: i128, quantity: i128) -> Result<Self, BidError> {
        // Cancel both factors before scaling large integer objectives.
        let common = gcd(total, quantity);
        let remaining = quantity / common;
        let scale = gcd(MICRO, remaining);
        Ok(Self {
            numerator: (total / common)
                .checked_mul(MICRO / scale)
                .ok_or(BidError::Overflow)?,
            denominator: remaining / scale,
        })
    }

    fn less_quote(self, quote: i128) -> Result<Self, BidError> {
        let invoice = quote
            .checked_mul(self.denominator)
            .ok_or(BidError::Overflow)?;
        Ok(Self {
            numerator: self
                .numerator
                .checked_sub(invoice)
                .ok_or(BidError::Overflow)?,
            denominator: self.denominator,
        })
    }

    pub fn as_ratio(self) -> (i128, i128) {
        (self.numerator, self.denominator)
    }

    pub fn floor(self) -> i128 {
        self.numerator.div_euclid(self.denominator)
    }

    // Compare fractional parts without cross products. Equal integer parts
    // reduce to a comparison of reciprocals in reverse order. Each remaining
    // denominator strictly decreases, even for near-i128-limit cargo sizes.
    fn fractions(self, rhs: Self) -> Ordering {
        let (mut a, mut b) = (
            self.numerator.rem_euclid(self.denominator),
            self.denominator,
        );
        let (mut c, mut d) = (rhs.numerator.rem_euclid(rhs.denominator), rhs.denominator);
        loop {
            if a == 0 || c == 0 {
                return a.cmp(&c);
            }
            // Swap the operands on inversion to preserve the ordering.
            (a, b, c, d) = (d, c, b, a);
            let order = (a / b).cmp(&(c / d));
            if !order.is_eq() {
                return order;
            }
            (a, c) = (a % b, c % d);
        }
    }

    fn beats(self, other: Self, margin: i128) -> bool {
        self.floor().checked_sub(margin).is_some_and(|n| {
            n.cmp(&other.floor())
                .then_with(|| self.fractions(other))
                .is_gt()
        })
    }

    // Greatest tick strictly below P*_low - max(0, competing headrooms) - δ.
    // A positive fractional difference allows the integer boundary itself.
    // Otherwise drop one microUSD before flooring to the signed tick grid.
    fn offer(self, rival: Self, tick: i128) -> Result<i128, BidError> {
        let step = i128::from(!self.fractions(rival).is_gt());
        self.floor()
            .checked_sub(rival.floor())
            .and_then(|n| n.checked_sub(DELTA_MICRO_USD_PER_BBL + step))
            .and_then(|n| n.div_euclid(tick).checked_mul(tick))
            .ok_or(BidError::Overflow)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Bid {
    terms: Terms,
    p_star: [Rate; 2],
    headroom: [Rate; 2],
}

impl Bid {
    pub fn terms(&self) -> Terms {
        self.terms
    }
    pub fn p_star_bounds(&self) -> [Rate; 2] {
        self.p_star
    }
    pub fn headroom_bounds(&self) -> [Rate; 2] {
        self.headroom
    }
}

pub fn price(base_micro_usd: i128, with_micro_usd: i128, terms: Terms) -> Result<Bid, BidError> {
    price_bounds([base_micro_usd; 2], [with_micro_usd; 2], terms)
}

/// Inclusive [lower, upper] objective bounds. Pair opposite endpoints so
/// the full uncertainty of both optimizations survives the subtraction.
pub fn price_bounds(
    base_micro_usd: [i128; 2],
    with_micro_usd: [i128; 2],
    terms: Terms,
) -> Result<Bid, BidError> {
    let [base_low, base_high] = base_micro_usd;
    let [with_low, with_high] = with_micro_usd;
    if base_low > base_high || with_low > with_high {
        return Err(BidError::ReversedBounds);
    }
    let freight = match terms.freight {
        Freight::Delivered => 0,
        Freight::Fob { cost_micro_usd } => cost_micro_usd,
    };
    if terms.quantity_micro_bbl <= 0
        || terms.tick_micro_usd_per_bbl <= 0
        || freight < 0
        || terms.risk_micro_usd < 0
    {
        return Err(BidError::InvalidTerms);
    }
    let net = |with: i128, base: i128| {
        let total = with
            .checked_sub(base)
            .and_then(|v| v.checked_sub(freight))
            .and_then(|v| v.checked_sub(terms.risk_micro_usd))
            .ok_or(BidError::Overflow)?;
        Rate::per_barrel(total, terms.quantity_micro_bbl)
    };
    let p_star = [net(with_low, base_high)?, net(with_high, base_low)?];
    let headroom = [
        p_star[0].less_quote(terms.quote_micro_usd_per_bbl)?,
        p_star[1].less_quote(terms.quote_micro_usd_per_bbl)?,
    ];
    Ok(Bid {
        terms,
        p_star,
        headroom,
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Choice {
    NoPurchase,
    /// Zero-based index in the input slate of feasible bids.
    Cargo(usize),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Ranking {
    /// The lower headroom strictly exceeds every competing upper headroom.
    pub strict: Option<Choice>,
    /// The same test with the additional $0.25/bbl margin.
    pub resolved: Option<Choice>,
    /// Each entry reprices just that cargo against all other original quotes.
    pub price_to_micro_usd_per_bbl: Vec<i128>,
}

impl Ranking {
    pub fn refusal_code(&self) -> Option<u16> {
        self.resolved.is_none().then_some(204)
    }
}

/// Keep the two largest upper endpoints, including a zero for no purchase.
/// Only the first can strictly dominate. Its own competitor is the second,
/// including on ties. Every other candidate must beat the first.
pub fn rank(bids: &[Bid]) -> Result<Ranking, BidError> {
    let mut leader = Choice::NoPurchase;
    let mut best = Rate::ZERO;
    let mut second: Option<Rate> = None;
    for (index, bid) in bids.iter().enumerate() {
        let high = bid.headroom[1];
        if high.beats(best, 0) {
            second = Some(best);
            best = high;
            leader = Choice::Cargo(index);
        } else if second.is_none_or(|rate| high.beats(rate, 0)) {
            second = Some(high);
        }
    }
    let low = match leader {
        Choice::NoPurchase => Rate::ZERO,
        Choice::Cargo(i) => bids[i].headroom[0],
    };
    let winner = |margin| {
        second
            .is_none_or(|rate| low.beats(rate, margin))
            .then_some(leader)
    };
    let mut offers = Vec::with_capacity(bids.len());
    for (index, bid) in bids.iter().enumerate() {
        let rival = if leader == Choice::Cargo(index) {
            second.unwrap_or(Rate::ZERO)
        } else {
            best
        };
        offers.push(bid.p_star[0].offer(rival, bid.terms.tick_micro_usd_per_bbl)?);
    }
    Ok(Ranking {
        strict: winner(0),
        resolved: winner(DELTA_MICRO_USD_PER_BBL),
        price_to_micro_usd_per_bbl: offers,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use Choice::{Cargo, NoPurchase};

    fn terms(quote: i128) -> Terms {
        Terms {
            quantity_micro_bbl: MICRO,
            quote_micro_usd_per_bbl: quote,
            freight: Freight::Delivered,
            risk_micro_usd: 0,
            tick_micro_usd_per_bbl: 10_000,
        }
    }

    #[test]
    fn worked_cargo_charges_freight_once_and_resolves_only_inside_the_tick() {
        let barrels = 600_000;
        let fob = Terms {
            quantity_micro_bbl: barrels * MICRO,
            freight: Freight::Fob {
                cost_micro_usd: barrels * 1_800_000,
            },
            risk_micro_usd: barrels * 400_000,
            ..terms(81_900_000)
        };
        let base = 5_000_000_000;
        let heavy = |terms| price(base, base + 84_700_000 * barrels, terms).unwrap();
        let light = price(base, base + 86_100_000, terms(85_700_000)).unwrap();
        assert_eq!(
            heavy(fob).p_star_bounds().map(Rate::as_ratio),
            [(82_500_000, 1); 2]
        );
        let delivered = Terms {
            quote_micro_usd_per_bbl: 83_700_000,
            freight: Freight::Delivered,
            ..fob
        };
        assert_eq!(
            heavy(delivered).headroom_bounds(),
            heavy(fob).headroom_bounds()
        );
        let ranking = rank(&[heavy(fob), light]).unwrap();
        assert_eq!(ranking.strict, Some(Cargo(0)));
        assert_eq!(ranking.resolved, None);
        assert_eq!(ranking.refusal_code(), Some(204));
        assert_eq!(ranking.price_to_micro_usd_per_bbl, [81_840_000, 85_240_000]);
        for (quote_micro_usd_per_bbl, expected) in [
            (81_850_000, None),
            (ranking.price_to_micro_usd_per_bbl[0], Some(Cargo(0))),
        ] {
            let result = rank(&[
                heavy(Terms {
                    quote_micro_usd_per_bbl,
                    ..fob
                }),
                light,
            ])
            .unwrap();
            assert_eq!(result.resolved, expected);
        }
    }

    #[test]
    fn opponent_upper_and_own_lower_include_both_solve_gaps() {
        let bid = |quote| {
            price_bounds(
                [100 * MICRO, 102 * MICRO],
                [120 * MICRO, 121 * MICRO],
                terms(quote),
            )
            .unwrap()
        };
        let candidate = bid(0);
        assert_eq!(
            candidate.p_star_bounds().map(Rate::as_ratio),
            [(18 * MICRO, 1), (21 * MICRO, 1)]
        );
        let other = price_bounds(
            [100 * MICRO, 102 * MICRO],
            [118 * MICRO, 119 * MICRO],
            terms(0),
        )
        .unwrap();
        // Overlap allows either to win. Against 19, a price of -1.25 only
        // reaches the margin. The first resolving cent is -1.26.
        let result = rank(&[candidate, other]).unwrap();
        assert_eq!(result.strict, None);
        assert_eq!(result.resolved, None);
        assert_eq!(result.price_to_micro_usd_per_bbl, [-1_260_000, -5_260_000]);
        assert_eq!(
            rank(&[bid(-1_260_000), other]).unwrap().resolved,
            Some(Cargo(0))
        );
        assert_eq!(rank(&[bid(-1_250_000), other]).unwrap().resolved, None);
    }

    #[test]
    fn no_purchase_is_a_real_competitor_and_zero_never_wins_a_tie() {
        let run = |net| rank(&[price(0, net, terms(0)).unwrap()]).unwrap();
        assert_eq!(rank(&[]).unwrap().resolved, Some(NoPurchase));
        assert_eq!(run(-250_001).resolved, Some(NoPurchase));
        assert_eq!(run(-250_000).resolved, None);
        assert_eq!(run(-1).strict, Some(NoPurchase));
        assert_eq!(run(0).strict, None);
        assert_eq!(run(1).strict, Some(Cargo(0)));
        assert_eq!(run(250_000).resolved, None);
        assert_eq!(run(250_001).resolved, Some(Cargo(0)));
        assert_eq!(run(250_001).price_to_micro_usd_per_bbl, [0]);
        let tie = price(0, MICRO, terms(0)).unwrap();
        let r = rank(&[tie, tie, tie]).unwrap();
        assert_eq!(r.strict, None);
        assert_eq!(r.price_to_micro_usd_per_bbl, [-260_000; 3]);
    }

    #[test]
    fn mixed_cargo_sizes_match_an_independent_cross_product_oracle() {
        let specs = [
            (1, 3, 0, 1),
            (5, 11, 121_212, 7),
            (7, 9, -50_000, 30_000),
            (-2, 15, 3, 11),
        ];
        let bids = specs.map(
            |(cash, quantity_micro_bbl, quote, tick_micro_usd_per_bbl)| {
                price(
                    0,
                    cash,
                    Terms {
                        quantity_micro_bbl,
                        tick_micro_usd_per_bbl,
                        ..terms(quote)
                    },
                )
                .unwrap()
            },
        );
        let result = rank(&bids).unwrap();
        assert_eq!(result.resolved, Some(Cargo(2)));
        for (i, &(cash, q, _, tick)) in specs.iter().enumerate() {
            let clears = |d: i128| {
                let surplus = cash * MICRO - (d + 250_000) * q;
                surplus > 0
                    && specs.iter().enumerate().all(|(j, &(v, n, ask, _))| {
                        i == j || surplus * n > (v * MICRO - ask * n) * q
                    })
            };
            let offer = result.price_to_micro_usd_per_bbl[i];
            assert_eq!(offer % tick, 0);
            assert!(clears(offer));
            assert!(!clears(offer + tick));
        }
        let pair = rank(&bids[..2]).unwrap();
        // 5/11 - 0.121212 beats 1/3 by less than one microUSD per barrel.
        assert_eq!(pair.strict, Some(Cargo(1)));
        assert_eq!(pair.resolved, None);
    }

    #[test]
    fn very_large_cargo_denominators_do_not_overflow_the_comparison() {
        let tiny = |quantity_micro_bbl| {
            price(
                0,
                1,
                Terms {
                    quantity_micro_bbl,
                    ..terms(0)
                },
            )
            .unwrap()
        };
        let result = rank(&[tiny(i128::MAX), tiny(i128::MAX - 1)]).unwrap();
        assert_eq!(result.strict, Some(Cargo(1)));
        assert_eq!(result.price_to_micro_usd_per_bbl, [-260_000, -250_000]);
        assert_eq!(
            price(0, i128::MAX, terms(0)).unwrap().p_star_bounds()[0].floor(),
            i128::MAX
        );
    }

    #[test]
    fn invalid_or_unrepresentable_inputs_do_not_publish_an_offer() {
        for t in [
            Terms {
                quantity_micro_bbl: 0,
                ..terms(0)
            },
            Terms {
                tick_micro_usd_per_bbl: -1,
                ..terms(0)
            },
            Terms {
                freight: Freight::Fob { cost_micro_usd: -1 },
                ..terms(0)
            },
            Terms {
                risk_micro_usd: -1,
                ..terms(0)
            },
        ] {
            assert_eq!(price(1, 2, t), Err(BidError::InvalidTerms));
        }
        for (base, with) in [([1, 0], [0, 1]), ([0, 1], [1, 0])] {
            assert_eq!(
                price_bounds(base, with, terms(0)),
                Err(BidError::ReversedBounds)
            );
        }
        assert_eq!(price(-1, i128::MAX, terms(0)), Err(BidError::Overflow));
        assert_eq!(price(0, 0, terms(i128::MIN)), Err(BidError::Overflow));
        let floor = price(0, i128::MIN, terms(0)).unwrap();
        assert_eq!(rank(&[floor]), Err(BidError::Overflow));
    }
}
