//! Finite-parcel processing value, independently priced by explicit enumeration.
#[path = "../examples/crude_slate/assays.rs"]
mod assays;

use forl_flowsheet::network::{Digest32, Stop, UnitId, WorkMeter, WorkUnits};
use forl_flowsheet::slate::portfolio::{Lot, Period, PortfolioError};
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
    Digest32::of("forl.portfolio.test", &[n])
}

fn routes(parcel: &CrudeParcel, choices: &[(i128, i128)]) -> RouteBook {
    let routes = choices
        .iter()
        .enumerate()
        .map(|(i, &(amount, value))| Route {
            name: format!("option-{i}"),
            physical: pin(i as u8),
            parcel: parcel.digest(),
            value_micro_usd: value,
            loads: Loads::from([(HydrogenNmol, amount)]),
        })
        .collect();
    RouteBook::new(parcel, pin(0), vec![routes]).unwrap()
}

fn period(committed: Vec<Lot<'_>>, cap: i128) -> Period<'_> {
    Period {
        edition: pin(10),
        prices: pin(0),
        committed,
        limits: Limits {
            site: UnitId::parse("slate/SITE-1").unwrap(),
            capacity: Loads::from([(HydrogenNmol, cap)]),
        },
    }
}

#[test]
fn rerouting_committed_lots_changes_the_incremental_value_even_when_the_cargo_fits() {
    let (a, b) = (assays::parcel(false), assays::parcel(true));
    let light = [(0, 10), (3, 50), (6, 70)];
    let heavy = [(1, -8), (4, 120), (6, 165)];
    let (l, h) = (routes(&a, &light), routes(&b, &heavy));
    let fixed = Lot {
        id: pin(1),
        parcel: &a,
        book: &l,
    };
    let cargo = Lot {
        id: pin(2),
        parcel: &b,
        book: &h,
    };
    for cap in 1..=13 {
        let site = period(vec![fixed], cap);
        let change = site.increment(cargo, &mut Meter(1000)).unwrap();
        let base = light
            .iter()
            .filter(|(q, _)| *q <= cap)
            .map(|(_, v)| *v)
            .max()
            .unwrap();
        let mut best = i128::MIN;
        for &(q, x) in &light {
            for &(r, y) in &heavy {
                if q + r <= cap {
                    best = best.max(x + y);
                }
            }
        }
        assert_eq!(change.base.value_micro_usd, base);
        assert_eq!(change.with.value_micro_usd, best);
        assert_eq!(change.incremental_micro_usd, best - base);
        assert_eq!(
            change.candidate_micro_usd - change.displaced_micro_usd,
            best - base
        );
        assert!(change.displaced_micro_usd >= 0);
        site.check(None, &change.base).unwrap();
        site.check(Some(cargo), &change.with).unwrap();
        assert!(site.check(None, &change.with).is_err());
        if cap == 6 {
            assert_eq!(change.with.choices, [0, 2]);
            assert_eq!(change.displaced_micro_usd, 60);
            assert_eq!(change.incremental_micro_usd, 105);
            assert!(change.binding.contains(&HydrogenNmol));
        }
        if cap == 1 {
            assert_eq!(change.incremental_micro_usd, -8);
        }
        if cap > 12 {
            assert_eq!(change.displaced_micro_usd, 0);
        }
    }
}

#[test]
fn distinct_lots_can_share_an_assay_but_a_single_lot_cannot_be_sold_twice() {
    let p = assays::parcel(true);
    let h = routes(&p, &[(1, 5)]);
    let lot = Lot {
        id: pin(1),
        parcel: &p,
        book: &h,
    };
    let second = Lot { id: pin(2), ..lot };
    let mut site = period(vec![lot], 2);
    assert_eq!(
        site.increment(lot, &mut Meter(1000)),
        Err(PortfolioError::DuplicateLot(lot.id))
    );
    let mut meter = Meter(1000);
    let change = site.increment(second, &mut meter).unwrap();
    assert_eq!(change.with.value_micro_usd, 10);
    assert_eq!(
        site.increment(second, &mut Meter(999 - meter.0)),
        Err(PortfolioError::Plan(PlanError::Stopped(Stop::Budget)))
    );
    site.edition = pin(11);
    assert!(site.check(Some(second), &change.with).is_err());
    let revised = assays::parcel_at(true, 2);
    assert_eq!(
        site.increment(
            Lot {
                parcel: &revised,
                ..second
            },
            &mut Meter(1000)
        ),
        Err(PortfolioError::Plan(PlanError::StaleParcel))
    );
    site.prices = pin(15);
    assert_eq!(
        site.increment(second, &mut Meter(1000)),
        Err(PortfolioError::InconsistentPrices)
    );
}

#[test]
fn an_empty_base_is_zero_and_infeasible_is_distinct_from_a_negative_bid() {
    let p = assays::parcel(true);
    let h = routes(&p, &[(2, -99)]);
    let cargo = Lot {
        id: pin(1),
        parcel: &p,
        book: &h,
    };
    let mut site = period(vec![], 1);
    assert_eq!(
        site.increment(cargo, &mut Meter(1000)),
        Err(PortfolioError::Plan(PlanError::NoFeasible))
    );
    site.limits.capacity.insert(HydrogenNmol, 2);
    let c = site.increment(cargo, &mut Meter(1000)).unwrap();
    assert!(c.base.choices.is_empty());
    assert_eq!(c.base.value_micro_usd, 0);
    assert_eq!(c.incremental_micro_usd, -99);
    assert_eq!(c.displaced_micro_usd, 0);
}
