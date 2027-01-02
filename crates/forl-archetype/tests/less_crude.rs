//! The refinery at less crude than usual, and with one of its two sulfur trains (BD-111).
//!
//! numbers: none (what is compared with stands beside each test)

use forl_archetype::choice::{Built, refusal};
use forl_archetype::flare::Release;
use forl_archetype::site::{self, Hour, cooling, crudes, weeping};
use forl_archetype::sulfur_trip::{FLARED_KG, TRAINS, Trip, trip, usual_load};
use std::sync::OnceLock;

fn built() -> &'static Built {
    static BUILT: OnceLock<Built> = OnceLock::new();
    BUILT.get_or_init(|| Built::for_leona().expect("the usual hour settles"))
}

/// With one of the two sulfur trains.
fn stopped() -> &'static Trip {
    static TRIP: OnceLock<Trip> = OnceLock::new();
    TRIP.get_or_init(|| trip(built(), 0, TRAINS - 1).expect("one train takes some crude"))
}

fn at(crude: f64) -> Hour {
    Hour {
        crude,
        ..Hour::default()
    }
}

/// Worked out by hand from the paper's two numbers: 0.6 is the root of the dry tray's drop over the liquid's head.
#[test]
fn a_tray_weeps_where_its_dry_drop_has_fallen_to_0_36_of_the_liquid() {
    // 100 mm of liquid in all, half of it on the tray: the dry half falls with the square of the load to 0.36 of the other at 0.6.
    let pascal = 9.806_65 * 700.0 * 0.100;
    let share = weeping::least_share(pascal, 700.0, 0.050).unwrap();
    assert!((share - 0.6).abs() < 1e-12, "{share}");
    // With 20 mm of liquid and 80 mm dry it can go down to 0.3.
    let share = weeping::least_share(pascal, 700.0, 0.020).unwrap();
    assert!((share - 0.3).abs() < 1e-12, "{share}");
    assert_eq!(weeping::least_share(pascal, 700.0, 0.101), None);
    // 0.28 bar over 42 trays.
    assert!((weeping::measured_pa() - 28_000.0 / 42.0).abs() < 1e-9);
}

/// All flows of both towers go with the crude, so no tray gets warmer or colder and every product keeps its share.
#[test]
fn a_tower_turned_down_keeps_every_tray_as_warm_as_it_was() {
    let basis = site::basis();
    let [usual, less] = [1.0, 0.8].map(|crude| site::towers_at(&basis, at(crude)).unwrap());
    for (usual, less) in usual.runs.iter().zip(&less.runs) {
        let (usual, less) = (&usual.tower, &less.tower);
        assert_eq!(usual.stages.len(), less.stages.len());
        for (a, b) in usual.stages.iter().zip(&less.stages) {
            assert!(
                (a.kelvin - b.kelvin).abs() < 1e-3,
                "{} {}",
                a.kelvin,
                b.kelvin
            );
        }
        let kg = |cuts: &[f64]| cuts.iter().sum::<f64>();
        for (a, b) in usual.sides.iter().zip(&less.sides) {
            let share = kg(&b.cuts) / kg(&a.cuts);
            assert!((share - 0.8).abs() < 1e-6, "{share}");
        }
    }
    let [a, b] = [&usual, &less].map(|towers| weeping::least_crude(&towers.runs[0]));
    assert!((a - b).abs() < 1e-5, "{a} {b}");
    println!(
        "told liquid {:.1} kg/m3, least crude {a:.4}",
        weeping::liquid_kg_m3(&usual.runs[0])
    );
    // With the lowest and the highest usual weir the answer stays between a half and two thirds.
    let liquid = weeping::liquid_kg_m3(&usual.runs[0]);
    let ends = weeping::usual_weirs_m()
        .map(|weir| weeping::least_share(weeping::measured_pa(), liquid, weir));
    let [low, high] = ends.map(Option::unwrap);
    println!("told least crude from {low:.4} to {high:.4}");
    assert!(
        0.45 < low && low < a && a < high && high < 0.70,
        "{low} {a} {high}"
    );
}

/// Plan section 16.2.7: a crude unit commanded to 40% of its design is refused as unstable, never answered with 40% of every product.
#[test]
fn a_crude_tower_below_its_least_feed_is_refused() {
    let basis = site::basis();
    let least = weeping::least_crude(&site::towers(&basis).unwrap().runs[0]);
    for crude in [0.4, least - 1e-4] {
        let error = site::run_in(&basis, at(crude), &built().site)
            .err()
            .expect("it weeps");
        let (code, words) = refusal(error);
        assert_eq!(code, Some(108), "{words}");
        assert!(
            words.contains("TOWER-1") && words.contains("least-feed"),
            "{words}"
        );
    }
}

/// The pilot tower was never measured with less than 2.16 kg/s of water.
#[test]
fn cells_of_the_cooling_tower_are_shut_before_they_run_dry() {
    let all = cooling::CELLS;
    assert_eq!(cooling::in_service(all * 2.17), all);
    assert_eq!(cooling::in_service(9.9 * all), all);
    let fewer = cooling::in_service(all * 1.08);
    assert!(fewer <= all / 2.0 && fewer > all / 2.0 - 1.5, "{fewer}");
}

/// The plan's coupling test: the sulfur that is left holds back the crude.
#[test]
fn with_one_sulfur_train_the_crude_falls_to_what_it_can_take() {
    // 8,380 kt in plants for 41,419 short tons a day.
    assert!((usual_load() - 0.611_02).abs() < 1e-4, "{}", usual_load());
    let one = trip(built(), 0, TRAINS - 1).unwrap();
    let (before, after) = (one.before.sulfur_t(), one.after.sulfur_t());
    println!(
        "told {before:.4} t/h, {after:.4} t/h at {:.4} of the crude",
        one.after.hour.crude
    );
    assert!((before / (2.0 * one.train_t) - usual_load()).abs() < 1e-9);
    assert!(
        after <= one.train_t && one.train_t - after <= 1e-3 * one.train_t,
        "{after}"
    );
    // Sulfur goes nearly with the crude: the beds stand, and a longer stay takes out a little more of it.
    let crude = one.after.hour.crude;
    assert!((crude - after / before).abs() < 0.02, "{crude}");
    assert!(crude > one.after.of("least_crude") / 100.0);
    for made in [&one.before, &one.after] {
        assert_eq!((made.of("atoms_lost"), made.of("heat_lost")), (0.0, 0.0));
    }
    for name in ["cooling_fans", "heat_into_the_tower"] {
        assert!(one.after.of(name) < one.before.of(name), "{name}");
    }
    // The hydrogen plant gets less natural gas, so it follows the crude.
    for name in ["product.hydrogen", "product.flue_gas"] {
        let left = one.after.of(name) / one.before.of(name);
        assert!((left - crude).abs() < 0.02, "{name}: {left}");
    }
    // What the flare burns is the sulfur that no train takes, as twice its weight of sulfur dioxide.
    let flared = one.flared_kg_h();
    assert!(
        (flared / (1e3 * (before - one.train_t)) - 1.998).abs() < 1e-3,
        "{flared}"
    );
    assert!((one.minutes().unwrap() * flared / 60.0 - FLARED_KG).abs() < 1e-9);
}

#[test]
fn the_flare_needs_natural_gas_for_the_acid_gas() {
    let trip = stopped();
    let release = trip.release.as_ref().expect("one train leaves some gas");
    // All sulfur that comes to the trains is hydrogen sulfide. What they make of it is a little less than what came.
    let kmol = trip.flared_kg_h() / 64.058;
    let scf = kmol / 0.453_592_37 * 385.3 / 60.0;
    let burned = release.gas.btu / (scf * 587.0);
    assert!((1.0..1.02).contains(&burned), "{burned}");
    let value = |block: &forl_unitops::flare::Block| block.zone.limit().unwrap().value();
    println!(
        "told {:.1} scf/min of {:.1} Btu/scf, {:.1} with {:.1} scf/min of steam; {:.1} kg/h of natural gas",
        release.gas.scf,
        release.gas.btu_scf().unwrap(),
        value(&release.alone),
        release.steam_scf,
        release.along_kg_h()
    );
    // 600 lb/h over 18.015 lb a pound-mole.
    assert!((release.steam_scf - 600.0 / 60.0 / 18.015 * 385.3).abs() < 0.01);
    assert!(!release.alone.zone.limit().unwrap().holds());
    assert!(release.mended.zone.limit().unwrap().holds());
    assert!((value(&release.mended) - 270.0).abs() < 1e-3);
    // The tip is wide enough for the largest release that it was built for, so this one hardly moves.
    let tip = release.alone.tip.limit().unwrap();
    assert!(tip.holds() && tip.value() < 10.0, "{tip:?}");
    // It leaves through a hole that is 16 inches wide.
    let area = std::f64::consts::PI * 64.0 / 144.0;
    assert!((tip.value() - release.gas.scf / 60.0 / area).abs() < 1e-9);
    // The same gas, twenty times as much of it, does not feel that steam.
    let large = Release::of(release.gas.times(20.0 * 60.0)).unwrap();
    assert!(large.alone.zone.limit().unwrap().holds());
    assert_eq!((large.along_scf, large.along_kg_h()), (0.0, 0.0));
}

#[test]
fn with_both_trains_nothing_changes_and_without_any_nothing_goes() {
    let both = trip(built(), 0, TRAINS).unwrap();
    assert_eq!(
        (both.after.hour.crude, both.flared_kg_h(), both.minutes()),
        (1.0, 0.0, None)
    );
    assert_eq!(both.before.rows, both.after.rows);
    assert!(both.release.is_none());
    let why = trip(built(), 0, 0)
        .err()
        .expect("no answer without a train")
        .1;
    assert!(why.starts_with("without a sulfur train"), "{why}");
}

/// The usual hour is the same bytes as before there was a share of the crude.
#[test]
fn a_share_of_one_changes_no_bit() {
    let usual = crudes::tower(crudes::leona());
    assert_eq!(crudes::at_load(usual.clone(), 1.0), usual);
}
