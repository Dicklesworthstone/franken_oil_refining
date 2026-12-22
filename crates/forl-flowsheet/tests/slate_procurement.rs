//! §15.8 finite cargo procurement across independent processing periods.
//! Tiny menus keep every joint feasible plan and displacement inspectable.
#[path = "../examples/crude_slate/assays.rs"]
mod assays;

use forl_flowsheet::network::{Digest32, SimTimeNs, Stop, UnitId, WorkMeter, WorkUnits};
use forl_flowsheet::slate::bid::{BidError, Choice, Freight, Terms};
use forl_flowsheet::slate::netback::{Channel, Netbacks, Sale, Sales, Vintage, Window};
use forl_flowsheet::slate::portfolio::{Lot, PortfolioError};
use forl_flowsheet::slate::procurement::{Cargo, Exclusion, ProcurementError, Slot, evaluate};
use forl_flowsheet::slate::{Limits, Loads, PlanError, Resource::HydrogenNmol, Route, RouteBook};
use forl_unitops::slate::CrudeParcel;

struct Meter(u64);

impl WorkMeter for Meter {
    fn charge(&mut self, work: WorkUnits) -> Result<(), Stop> {
        self.0 = self.0.checked_sub(work.0).ok_or(Stop::Budget)?;
        Ok(())
    }

    fn remaining(&self) -> WorkUnits {
        WorkUnits(self.0)
    }
}

fn pin(n: u8) -> Digest32 {
    Digest32::of("forl.procurement.test", &[n])
}

fn strip(as_of: i64, start: i64, end: i64) -> Netbacks {
    let window = Window {
        as_of: SimTimeNs(as_of),
        start: SimTimeNs(start),
        end: SimTimeNs(end),
    };
    let curve = Vintage {
        source: pin(100),
        known_at: window.as_of,
        start: window.start,
        end: window.end,
    };
    let rules = Vintage {
        source: pin(101),
        ..curve
    };
    let sale = Sale {
        destination: pin(102),
        channel: Channel::Export,
        forward: 1_000_000,
        linehaul: 0,
        terminal: 0,
        loss: 0,
        quality: 0,
        credit: 0,
        programs: 0,
    };
    Netbacks::new(
        window,
        curve,
        rules,
        Sales {
            treated_oil: sale,
            downgraded_oil: sale,
            recovered_sulfur: sale,
            untreated_residue: sale,
            coke: sale,
            gas: sale,
            naphtha: sale,
            gas_oil: sale,
        },
        0,
        0,
    )
    .unwrap()
}

fn routes(p: &CrudeParcel, prices: &Netbacks, menu: &[(i128, i128)]) -> RouteBook {
    let choices = menu
        .iter()
        .enumerate()
        .map(|(i, &(usage, value))| Route {
            name: format!("route-{i}"),
            parcel: p.digest(),
            physical: pin(i as u8),
            value_micro_usd: value,
            loads: Loads::from([(HydrogenNmol, usage)]),
        })
        .collect();
    RouteBook::new(p, prices.digest(), vec![choices]).unwrap()
}

fn lot<'a>(id: u8, parcel: &'a CrudeParcel, book: &'a RouteBook) -> Lot<'a> {
    Lot {
        id: pin(id),
        parcel,
        book,
    }
}

fn slot<'a>(netbacks: &'a Netbacks, cap: i128, committed: Vec<Lot<'a>>) -> Slot<'a> {
    Slot {
        netbacks,
        committed,
        limits: Limits {
            site: UnitId::parse("slate/SITE-1").unwrap(),
            capacity: Loads::from([(HydrogenNmol, cap)]),
        },
    }
}

fn cargo<'a>(id: u8, parcel: &'a CrudeParcel, books: Vec<Option<&'a RouteBook>>) -> Cargo<'a> {
    Cargo {
        id: pin(id),
        parcel,
        books,
        admission: Some(pin(id + 50)),
        terms: Terms {
            quantity_micro_bbl: 1_000_000,
            quote_micro_usd_per_bbl: 0,
            tick_micro_usd_per_bbl: 10_000,
            freight: Freight::Delivered,
            risk_micro_usd: 0,
        },
    }
}

#[test]
fn processing_later_can_beat_both_the_higher_gross_and_the_higher_joint_objective() {
    let (a, b) = (assays::parcel(false), assays::parcel(true));
    let (early, late) = (strip(4, 10, 20), strip(4, 20, 30));
    let e = routes(&a, &early, &[(2, 1_000_000), (6, 9_000_000)]);
    let l = routes(&a, &late, &[(2, 1_000_000), (6, 3_000_000)]);
    let slots = [
        slot(&early, 6, vec![lot(1, &a, &e)]),
        slot(&late, 6, vec![lot(2, &a, &l)]),
    ];
    let first = routes(&b, &early, &[(4, 12_000_000)]);
    let next = routes(&b, &late, &[(4, 9_000_000)]);
    let rival = routes(&a, &late, &[(0, 900_000)]);
    let mut offers = [
        cargo(3, &b, vec![Some(&first), Some(&next)]),
        cargo(4, &a, vec![None, Some(&rival)]),
    ];
    offers[0].terms.quantity_micro_bbl = 2_000_000;
    offers[0].terms.quote_micro_usd_per_bbl = 2_000_000;
    offers[0].terms.freight = Freight::Fob {
        cost_micro_usd: 600_000,
    };
    offers[0].terms.risk_micro_usd = 400_000;
    let answer = evaluate(&slots, &offers, &mut Meter(1000)).unwrap();
    assert_eq!(answer.base_micro_usd, 12_000_000);
    assert_eq!(answer.base.len(), 2);
    assert_eq!(answer.base[0].value_micro_usd, 9_000_000);
    assert_eq!(answer.base[1].value_micro_usd, 3_000_000);
    assert_eq!(answer.alternatives.len(), 2);
    assert!(answer.excluded.is_empty());
    let chosen = &answer.alternatives[0];
    // Early replaces 9 by 13. Late replaces 3 by 10. Only the latter
    // adds 7 to the full horizon, leaving the first slot untouched.
    assert_eq!(chosen.id, pin(3));
    assert_eq!(chosen.admission, pin(53));
    assert_eq!(chosen.period, 1);
    assert!(chosen.blocked.is_empty());
    assert_eq!(chosen.change.base, answer.base[1]);
    assert_eq!(chosen.change.base.choices, [1]);
    assert_eq!(chosen.change.with.choices, [0, 0]);
    assert_eq!(chosen.change.with.used[&HydrogenNmol], 6);
    assert!(chosen.change.binding.contains(&HydrogenNmol));
    assert_eq!(chosen.change.candidate_micro_usd, 9_000_000);
    assert_eq!(chosen.change.displaced_micro_usd, 2_000_000);
    assert_eq!(chosen.change.incremental_micro_usd, 7_000_000);
    assert_eq!(chosen.with_micro_usd, 19_000_000);
    assert_eq!(chosen.bid.p_star_bounds()[0].as_ratio(), (3_000_000, 1));
    assert_eq!(chosen.bid.headroom_bounds()[0].as_ratio(), (1_000_000, 1));
    // Independent alternatives compete against the same committed base.
    assert_eq!(answer.alternatives[1].with_micro_usd, 12_900_000);
    assert_eq!(answer.ranking.strict, Some(Choice::Cargo(0)));
    assert_eq!(answer.ranking.refusal_code(), Some(204));
    assert_eq!(
        answer.ranking.price_to_micro_usd_per_bbl,
        [1_840_000, -360_000]
    );
    offers[0].terms.quote_micro_usd_per_bbl = answer.ranking.price_to_micro_usd_per_bbl[0];
    let repriced = evaluate(&slots, &offers, &mut Meter(1000)).unwrap();
    assert_eq!(repriced.ranking.resolved, Some(Choice::Cargo(0)));
    assert_eq!(repriced.alternatives[0].change, chosen.change);
}

#[test]
fn only_joint_capacity_failures_block_a_slot_and_losses_still_face_no_purchase() {
    let (a, b) = (assays::parcel(false), assays::parcel(true));
    let (early, mid, late) = (strip(4, 10, 20), strip(4, 20, 30), strip(4, 30, 40));
    let fixed = routes(&a, &early, &[(4, 1_000_000)]);
    let slots = [
        slot(&early, 5, vec![lot(1, &a, &fixed)]),
        slot(&mid, 5, vec![]),
        slot(&late, 5, vec![]),
    ];
    let fits_alone = routes(&b, &early, &[(2, 9_000_000)]);
    assert!(fits_alone.solve(&slots[0].limits, &mut Meter(100)).is_ok());
    let loss = routes(&b, &late, &[(2, -800_000)]);
    let barred = routes(&b, &mid, &[(1, 99_000_000)]);
    let mut denied = cargo(2, &b, vec![None, Some(&barred), None]);
    denied.admission = None;
    let offers = [
        denied,
        cargo(3, &b, vec![None, None, None]),
        cargo(4, &b, vec![Some(&fits_alone), None, None]),
        cargo(5, &b, vec![Some(&fits_alone), None, Some(&loss)]),
    ];
    let result = evaluate(&slots, &offers, &mut Meter(1000)).unwrap();
    assert_eq!(result.excluded.len(), 3);
    assert!(result.excluded.contains(&(pin(2), Exclusion::Receiving)));
    assert!(result.excluded.contains(&(pin(3), Exclusion::Unavailable)));
    assert!(result.excluded.contains(&(pin(4), Exclusion::Capacity)));
    assert_eq!(result.alternatives.len(), 1);
    let alt = &result.alternatives[0];
    assert_eq!(alt.id, pin(5));
    assert_eq!(alt.blocked, [0]);
    assert_eq!(alt.period, 2);
    assert_eq!(alt.with_micro_usd, 200_000);
    assert_eq!(alt.bid.p_star_bounds()[0].floor(), -800_000);
    assert_eq!(result.ranking.resolved, Some(Choice::NoPurchase));
    let none = evaluate(&slots, &offers[..3], &mut Meter(1000)).unwrap();
    assert!(none.alternatives.is_empty());
    assert_eq!(none.ranking.resolved, Some(Choice::NoPurchase));
}

#[test]
fn an_equal_increment_keeps_the_earliest_period_and_a_late_stop_invalidates_the_whole_result() {
    let p = assays::parcel(true);
    let (early, late) = (strip(4, 10, 20), strip(4, 20, 30));
    let a = routes(&p, &early, &[(2, 500_000), (3, 2_000_000)]);
    let b = routes(&p, &late, &[(4, 2_000_000)]);
    let c = routes(&p, &late, &[(2, 1_000_000), (3, 4_000_000)]);
    let slots = [slot(&early, 4, vec![]), slot(&late, 4, vec![])];
    let offers = [
        cargo(1, &p, vec![Some(&a), Some(&b)]),
        cargo(2, &p, vec![None, Some(&c)]),
    ];
    let mut meter = Meter(1000);
    let result = evaluate(&slots, &offers, &mut meter).unwrap();
    assert_eq!(result.base_micro_usd, 0);
    assert_eq!(result.alternatives[0].period, 0);
    assert_eq!(result.alternatives[0].with_micro_usd, 2_000_000);
    assert_eq!(result.ranking.resolved, Some(Choice::Cargo(1)));
    let cost = 1000 - meter.0;
    assert!(cost >= 5);
    for units in [0, cost - 1] {
        let mut short = Meter(units);
        assert_eq!(
            evaluate(&slots, &offers, &mut short),
            Err(ProcurementError::Portfolio(PortfolioError::Plan(
                PlanError::Stopped(Stop::Budget)
            )))
        );
        assert_eq!(short.0, 0);
    }
}

#[test]
fn a_gap_overlap_different_site_or_future_as_of_invalidates_the_horizon() {
    let p = assays::parcel(true);
    let early = strip(4, 10, 20);
    let book = routes(&p, &early, &[(1, 1)]);
    let offers = [cargo(1, &p, vec![Some(&book), None])];
    assert_eq!(
        evaluate(&[], &[], &mut Meter(1000)),
        Err(ProcurementError::InvalidWindow)
    );
    for bad in [strip(4, 19, 30), strip(4, 21, 30), strip(8, 20, 30)] {
        let slots = [slot(&early, 4, vec![]), slot(&bad, 4, vec![])];
        assert_eq!(
            evaluate(&slots, &offers, &mut Meter(1000)),
            Err(ProcurementError::InvalidWindow)
        );
    }
    let later = strip(4, 20, 30);
    let mut slots = [slot(&early, 4, vec![]), slot(&later, 4, vec![])];
    assert!(evaluate(&slots, &offers, &mut Meter(1000)).is_ok());
    slots[1].limits.site = UnitId::parse("slate/SITE-2").unwrap();
    assert_eq!(
        evaluate(&slots, &offers, &mut Meter(1000)),
        Err(ProcurementError::InvalidWindow)
    );
}

#[test]
fn a_stale_later_book_or_reused_physical_lot_cannot_hide_behind_a_valid_first_slot() {
    use ProcurementError::*;
    let p = assays::parcel_at(true, 2);
    let old = assays::parcel(true);
    let (early, late) = (strip(4, 10, 20), strip(4, 20, 30));
    assert_eq!(early.deck(), late.deck());
    assert_ne!(early.digest(), late.digest());
    let first = routes(&p, &early, &[(1, 100)]);
    let next = routes(&p, &late, &[(1, 50)]);
    let stale = routes(&old, &late, &[(1, 50)]);
    let slots = [
        slot(&early, 4, vec![lot(1, &p, &first)]),
        slot(&late, 4, vec![]),
    ];
    let mut bad_volume = cargo(2, &p, vec![None, Some(&next)]);
    bad_volume.terms.quantity_micro_bbl = 0;
    let mut unsigned = cargo(2, &p, vec![None, Some(&next)]);
    unsigned.admission = Some(Digest32::from_bytes([0; 32]));
    for (invalid, reason) in [
        (bad_volume, Bid(BidError::InvalidTerms)),
        (unsigned, MissingReceipt),
        (cargo(2, &p, vec![Some(&first)]), InvalidWindow),
        (
            cargo(2, &p, vec![Some(&first), Some(&stale)]),
            Portfolio(PortfolioError::Plan(PlanError::StaleParcel)),
        ),
        (
            cargo(2, &p, vec![Some(&first), Some(&first)]),
            Portfolio(PortfolioError::InconsistentPrices),
        ),
        (cargo(1, &p, vec![None, Some(&next)]), DuplicateLot(pin(1))),
    ] {
        assert_eq!(evaluate(&slots, &[invalid], &mut Meter(1000)), Err(reason));
    }
    let offers = [
        cargo(3, &p, vec![Some(&first), None]),
        cargo(3, &p, vec![None, Some(&next)]),
    ];
    assert_eq!(
        evaluate(&slots, &offers, &mut Meter(1000)),
        Err(DuplicateLot(pin(3)))
    );
    let twice = [
        slot(&early, 4, vec![lot(1, &p, &first)]),
        slot(&late, 4, vec![lot(1, &p, &next)]),
    ];
    assert_eq!(
        evaluate(&twice, &offers[..1], &mut Meter(1000)),
        Err(DuplicateLot(pin(1)))
    );
}

#[test]
fn infeasible_commitments_and_overflow_are_errors_not_candidate_exclusions() {
    let p = assays::parcel(false);
    let (early, late) = (strip(4, 10, 20), strip(4, 20, 30));
    let first = routes(&p, &early, &[(1, i128::MAX)]);
    let more = routes(&p, &late, &[(1, 1)]);
    let offers = [cargo(3, &p, vec![None, Some(&more)])];
    for (cap, committed, reason) in [
        (
            0,
            vec![],
            ProcurementError::Portfolio(PortfolioError::Plan(PlanError::NoFeasible)),
        ),
        (1, vec![lot(2, &p, &more)], ProcurementError::Overflow),
        (1, vec![], ProcurementError::Overflow),
    ] {
        let slots = [
            slot(&early, cap, vec![lot(1, &p, &first)]),
            slot(&late, 4, committed),
        ];
        assert_eq!(evaluate(&slots, &offers, &mut Meter(1000)), Err(reason));
    }
}
