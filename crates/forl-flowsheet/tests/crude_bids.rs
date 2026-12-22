//! Two segregated crude receipts and one actual competing commitment.
#[allow(dead_code)]
#[path = "../examples/crude_bids.rs"]
mod bids;

use bids::{QUOTES, TANK_FG, compare};
use forl_flowsheet::slate::Resource::{CokerFeedFg, FuelOilFg, HydrogenNmol};
use forl_flowsheet::slate::bid::Choice::{Cargo, NoPurchase};
use forl_flowsheet::slate::procurement::Exclusion;

#[test]
fn the_heavy_cargo_displaces_light_residue_and_loses_its_advantage_under_hydrogen_scarcity() {
    let normal = compare(4_000_000_000, TANK_FG, QUOTES).unwrap();
    let scarce = compare(3_000_000_000, TANK_FG, QUOTES).unwrap();
    assert_eq!(normal.base_micro_usd, scarce.base_micro_usd);
    assert_eq!(normal.ranking.resolved, Some(Cargo(1)));
    assert_eq!(scarce.ranking.resolved, Some(Cargo(0)));
    assert_eq!(normal.alternatives.len(), 2);
    assert!(normal.excluded.is_empty());
    let light = &normal.alternatives[0];
    let heavy = &normal.alternatives[1];
    assert_eq!(light.bid.terms().quantity_micro_bbl, 13_089);
    assert_eq!(heavy.bid.terms().quantity_micro_bbl, 14_297);
    assert_ne!(light.admission, heavy.admission);
    assert_eq!(light.change.displaced_micro_usd, 0);
    assert_eq!(light.change.with.choices, [0, 0, 0, 0]);
    assert_eq!(heavy.period, 0);
    assert_eq!(heavy.change.base.choices, [0, 0]);
    assert_eq!(heavy.change.with.choices, [0, 1, 1, 0]);
    assert_eq!(heavy.change.with.used[&FuelOilFg], 274_040_000_000_000_000);
    assert_eq!(
        heavy.change.with.used[&CokerFeedFg],
        701_100_000_000_000_000
    );
    assert!(heavy.change.binding.contains(&CokerFeedFg));
    assert!(heavy.change.binding.contains(&HydrogenNmol));
    assert!(heavy.change.displaced_micro_usd > 0);
    assert_eq!(
        normal.base_micro_usd + heavy.change.candidate_micro_usd - heavy.change.displaced_micro_usd,
        heavy.with_micro_usd
    );
    assert_eq!(scarce.alternatives[1].change.with.choices, [0, 1, 0, 0]);
    assert!(heavy.bid.headroom_bounds()[0].floor() > 0);
    assert!(scarce.alternatives[1].bid.headroom_bounds()[0].floor() < 0);
    assert_eq!(light.bid, scarce.alternatives[0].bid);
}

#[test]
fn an_ineligible_tank_path_never_competes_even_at_a_zero_invoice() {
    assert!(compare(4_000_000_000, 1_685_540_000_000_000_000 - 1, QUOTES).is_err());
    let exact = 2_136_600_000_000_000_000;
    let feasible = compare(4_000_000_000, exact, [QUOTES[0], 0]).unwrap();
    let blocked = compare(4_000_000_000, exact - 1, [QUOTES[0], 0]).unwrap();
    assert_eq!(feasible.ranking.resolved, Some(Cargo(1)));
    assert_eq!(
        blocked.excluded,
        [(feasible.alternatives[1].id, Exclusion::Receiving)]
    );
    assert_eq!(blocked.alternatives.len(), 1);
    assert_eq!(blocked.alternatives[0].bid, feasible.alternatives[0].bid);
    assert_eq!(blocked.ranking.resolved, Some(Cargo(0)));
}

#[test]
fn when_the_first_period_is_full_only_the_later_strip_and_shutdown_routes_count() {
    let deferred = compare(1_500_000_000, TANK_FG, QUOTES).unwrap();
    assert_eq!(deferred.alternatives.len(), 2);
    for cargo in deferred.alternatives {
        assert_eq!(cargo.blocked, [0]);
        assert_eq!(cargo.period, 1);
        assert_eq!(cargo.change.base.value_micro_usd, 0);
        assert_eq!(cargo.change.with.choices, [0, 1]);
        assert_eq!(cargo.change.with.used[&CokerFeedFg], 0);
        assert_eq!(cargo.change.displaced_micro_usd, 0);
    }
    let expensive = compare(4_000_000_000, TANK_FG, [150_000_000; 2]).unwrap();
    assert_eq!(expensive.ranking.resolved, Some(NoPurchase));
}

#[test]
fn a_resolving_offer_clears_every_rival_and_a_single_higher_tick_does_not() {
    let run = |light| compare(4_000_000_000, TANK_FG, [light, QUOTES[1]]).unwrap();
    let initial = run(QUOTES[0]);
    let boundary = initial.ranking.price_to_micro_usd_per_bbl[0];
    let tick = initial.alternatives[0].bid.terms().tick_micro_usd_per_bbl;
    assert!(boundary < QUOTES[0]);
    assert_eq!(run(boundary).ranking.resolved, Some(Cargo(0)));
    assert_ne!(run(boundary + tick).ranking.resolved, Some(Cargo(0)));
}
