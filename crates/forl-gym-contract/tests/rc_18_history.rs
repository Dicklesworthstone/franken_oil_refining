//! Which receipts an order book has applied, and in which order, stays under its digest for good (RC-18.4).
//!
//! In a build with debug assertions every `digest()` below makes the digest of that history again from all its entries and stops if
//! the two differ. The runs add that a refused receipt, one that comes twice and one on a copy that is dropped leave no trace.
use forl_gym_contract::*;
use forl_types::{Digest32, SeatId, SimDurationNs, SimTimeNs};
use std::collections::BTreeMap;

/// A fixed sequence of numbers without a pattern (xorshift).
struct Random(u64);
impl Random {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

fn order_id(number: u64) -> StandingOrderId {
    StandingOrderId::parse(&format!("SO-{number}")).unwrap()
}

fn seat(name: &str) -> SeatId {
    SeatId::parse(name).unwrap()
}

fn order(number: u64, expires: i64) -> StandingOrder {
    let digest = |label: &str| Digest32::of_content(label.as_bytes());
    StandingOrder {
        id: order_id(number),
        seat: seat("seat-planner-1"),
        scope: OrderScope(digest("scope")),
        rule: PolicyIr {
            inputs: Vec::new(),
            outputs: Vec::new(),
            rules: Vec::new(),
            counters: Vec::new(),
        },
        limits: EnvelopeRef(digest("envelope")),
        escalate_when: Vec::new(),
        critical: Vec::new(),
        expires: SimTimeNs(expires),
        renew_lead_ns: SimDurationNs(100),
        fallback: SafeFallbackRef(digest("fallback")),
        cost_bound: IrCost(100_000),
    }
}

fn planner(op: StandingOrderOp) -> OrderReceipt {
    OrderReceipt {
        seat: seat("seat-planner-1"),
        op,
    }
}

fn install(number: u64, expires: i64) -> OrderReceipt {
    planner(StandingOrderOp::Install(order(number, expires)))
}

fn revoke(number: u64, reason: &str) -> OrderReceipt {
    planner(StandingOrderOp::Revoke {
        id: order_id(number),
        reason: reason.into(),
    })
}

fn book(receipts: &[OrderReceipt]) -> OrderBook {
    let mut book = OrderBook::default();
    for receipt in receipts {
        assert_eq!(book.apply(receipt), Ok(true));
    }
    book
}

/// Twenty receipts that the book takes: orders come, change and go.
fn receipts(seed: u64) -> Vec<OrderReceipt> {
    let mut random = Random(seed);
    let mut standing: BTreeMap<u64, i64> = BTreeMap::new();
    let mut taken = Vec::new();
    for step in 0..20 {
        let expires = 1_000 + step as i64;
        let held = standing.keys().copied().collect::<Vec<_>>();
        let pick = random.below(3);
        if held.is_empty() || pick == 0 {
            taken.push(install(step, expires));
            standing.insert(step, expires);
            continue;
        }
        let old = held[random.below(held.len() as u64) as usize];
        standing.remove(&old);
        if pick == 1 {
            taken.push(revoke(old, &format!("reason {step}")));
        } else {
            taken.push(planner(StandingOrderOp::Replace {
                supersedes: order_id(old),
                next: order(step, expires),
            }));
            standing.insert(step, expires);
        }
    }
    taken
}

#[test]
fn incremental_equals_full() {
    for seed in 1..=1000 {
        let receipts = receipts(seed);
        let mut detours = OrderBook::default();
        for (step, receipt) in receipts.iter().enumerate() {
            let before = detours.digest();
            let mut copy = detours.clone();
            assert_eq!(copy.apply(&install(500, 1)), Ok(true));
            assert_ne!(copy.digest(), before);
            assert!(detours.apply(&revoke(600, "unknown")).is_err());
            if step > 0 {
                assert_eq!(detours.apply(&receipts[step - 1]), Ok(false));
            }
            assert_eq!(detours.digest(), before);
            assert_eq!(detours.apply(receipt), Ok(true));
        }
        let straight = book(&receipts);
        assert_eq!(detours, straight);
        assert_eq!(detours.digest(), straight.digest());
    }
}

#[test]
fn rollback_restores_head() {
    let mut book = book(&[install(1, 10)]);
    let (kept, before) = (book.clone(), book.digest());
    assert_eq!(book.apply(&install(2, 20)), Ok(true));
    let after = book.digest();
    assert_ne!(after, before);
    book = kept;
    assert_eq!(book.digest(), before);
    assert_eq!(book.apply(&install(2, 20)), Ok(true));
    assert_eq!(book.digest(), after);
}

/// The same orders stand at the end. Only the receipts of the way there differ.
#[test]
fn any_change_changes_head() {
    let after = |reasons: [&str; 3]| {
        let mut way = Vec::new();
        for (number, reason) in (1..).zip(reasons) {
            way.push(install(number, 10));
            way.push(revoke(number, reason));
        }
        way.push(install(9, 10));
        book(&way).digest()
    };
    let whole = after(["a", "b", "c"]);
    for changed in [["x", "b", "c"], ["a", "x", "c"], ["a", "b", "x"]] {
        assert_ne!(after(changed), whole);
    }
}

#[test]
fn history_order_matters() {
    let one = book(&[install(1, 10), install(2, 20)]);
    let other = book(&[install(2, 20), install(1, 10)]);
    for number in [1, 2] {
        assert_eq!(one.get(&order_id(number)), other.get(&order_id(number)));
    }
    assert_ne!(one.digest(), other.digest());
}
