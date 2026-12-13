//! Actual conversion, drum residence and finite coke storage on one clock.
#[allow(dead_code)]
#[path = "../examples/coker_campaign.rs"]
mod fixture;

use fixture::{Action, COKE, DriverError, FEED, FG_PER_GRAM, HOUR_NS, KernelError,
    Materials, Meter, budget, event, id, port, simulation, tank};
use forl_flowsheet::network::{MaterialAmount, SimTimeNs, StreamInventory};
use forl_flowsheet::network::coker::DrumBankError;
use forl_flowsheet::RunError;
use forl_tankage::TankError;
use forl_world::SettlementError;
use forl_world::scheduling::{AdvanceError, OperationalDriver, OperationalEffect};

fn coke_fg(inventory: &StreamInventory) -> i128 {
    // Independent formula: the synthetic coke account is elemental carbon.
    match inventory.rows().get(&COKE) {
        Some(MaterialAmount::Species { umol, carry_nmol }) =>
            (i128::from(*umol) * 1000 + i128::from(*carry_nmol)) * 12_000_000,
        None => 0,
        _ => panic!("unexpected coke account"),
    }
}

#[test]
fn day_decisions_follow_real_drum_edges_and_do_not_ship_coke_before_cutting() {
    let m = Materials::new();
    let mut run = simulation(&m, 2000, 300, vec![]);
    let report = run.advance_until(SimTimeNs(72 * HOUR_NS), budget(), &mut Meter(100_000));
    assert!(report.is_complete(), "{:?}", report.halt);
    assert_eq!(report.events_attempted, 0);
    let mut cuts = Vec::new();
    for boundary in &report.boundaries {
        let interval = boundary.interval.as_ref().unwrap();
        let coke = coke_fg(&interval.flowsheet.products[&port("DRUMS", 2)].inventory);
        if coke > 0 { cuts.push((interval.receipt.end().0 / HOUR_NS, coke / FG_PER_GRAM)); }
        assert_eq!(interval.flowsheet.receipt.energy.residual_j, 0);
        for name in ["REACTORA", "REACTORB"] {
            assert_eq!(interval.flowsheet.units[&id(name)].reaction_extents.len(), 1);
        }
    }
    // All drums start empty, including those whose phase began before t=0.
    // The first cut is the eight-hour startup fill, not a fictitious full drum.
    assert_eq!(cuts, vec![(20, 96), (28, 192), (36, 192), (44, 192), (52, 192), (60, 192), (68, 192)]);
    let pit = run.state().farm().tank(&tank(3)).unwrap();
    assert_eq!(pit.mass_fg(), 1248 * FG_PER_GRAM as u128);
    let held: i128 = run.state().process().holdups[&id("DRUMS")].iter()
        .map(|stock| coke_fg(&stock.inventory)).sum();
    assert_eq!(held, 480 * FG_PER_GRAM);
    // Two feeds each supply 72 mol; each converted mole produces 12 g carbon.
    assert_eq!(held + pit.mass_fg() as i128, 2 * 72 * 12 * FG_PER_GRAM);
    for number in [1, 2] {
        assert_eq!(run.state().farm().tank(&tank(number)).unwrap().inventory().rows()[&FEED],
            MaterialAmount::Species { umol: 928_000_000, carry_nmol: 0 });
    }
}

#[test]
fn observation_and_stop_refinement_preserve_actual_conversion_and_delayed_delivery() {
    let m = Materials::new();
    let mut coarse = simulation(&m, 2000, 300, vec![]);
    let mut fine = simulation(&m, 2000, 300, vec![event(51 * HOUR_NS / 2, "drum-reading", Action::Observe)]);
    let before_cut = fine.advance_until(SimTimeNs(15 * HOUR_NS / 2), budget(), &mut Meter(100_000));
    assert!(before_cut.is_complete(), "{:?}", before_cut.halt);
    assert_eq!(fine.state().farm().tank(&tank(3)).unwrap().mass_fg(), 0);
    for run in [&mut coarse, &mut fine] {
        let report = run.advance_until(SimTimeNs(72 * HOUR_NS), budget(), &mut Meter(100_000));
        assert!(report.is_complete(), "{:?}", report.halt);
    }
    assert_eq!(fine.driver().observations.len(), 1);
    assert_eq!(coarse.state().process(), fine.state().process());
    assert_eq!(coarse.state().process_sequence().totals(), fine.state().process_sequence().totals());
    for number in [1, 2, 3] {
        assert_eq!(coarse.state().farm().tank(&tank(number)).unwrap().inventory(),
            fine.state().farm().tank(&tank(number)).unwrap().inventory());
    }
}

#[test]
fn full_coke_receiver_rolls_back_feed_reaction_cut_and_time_then_a_real_lift_allows_retry() {
    let m = Materials::new();
    let mut run = simulation(&m, 200, 300, vec![]);
    let first = run.advance_until(SimTimeNs(27 * HOUR_NS), budget(), &mut Meter(100_000));
    assert!(first.is_complete(), "{:?}", first.halt);
    let before = (run.digest(), run.head(), run.state().digest(), run.state().head(), run.driver().digest());
    let stocks = run.state().process().clone();
    let feed = run.state().farm().tank(&tank(1)).unwrap().inventory().clone();
    assert_eq!(coke_fg(&stocks.holdups[&id("DRUMS")][0].inventory), 192 * FG_PER_GRAM);
    assert_eq!(run.state().farm().tank(&tank(3)).unwrap().mass_fg(), 96 * FG_PER_GRAM as u128);
    let mut meter = Meter(1000);
    let failed = run.advance_until(SimTimeNs(28 * HOUR_NS), budget(), &mut meter);
    assert!(matches!(failed.halt, Some(AdvanceError::Driver {
        source: DriverError::Process(SettlementError::Tank { source: TankError::MaximumMassExceeded { .. }, .. }), ..
    })));
    assert!(failed.boundaries.is_empty());
    assert!(meter.0 < 1000);
    assert_eq!(run.now(), SimTimeNs(27 * HOUR_NS));
    assert_eq!((run.digest(), run.head(), run.state().digest(), run.state().head(), run.driver().digest()), before);
    assert_eq!(run.state().process(), &stocks);
    assert_eq!(run.state().farm().tank(&tank(1)).unwrap().inventory(), &feed);

    // Clear only accepted pit stock at the current boundary. The failed cut
    // remains in its drum until the subsequent accepted interval.
    run.enqueue(vec![event(27 * HOUR_NS, "lift-accepted-coke", Action::LiftCoke)]).unwrap();
    let lift = run.advance_until(SimTimeNs(27 * HOUR_NS), budget(), &mut Meter(1000));
    assert!(lift.is_complete(), "{:?}", lift.halt);
    match &lift.boundaries[0].events[0].effect {
        OperationalEffect::Logistics(result) => {
            assert_eq!(result.exports.values().map(|contents| coke_fg(contents.inventory())).sum::<i128>(), 96 * FG_PER_GRAM);
        },
        _ => panic!("expected actual coke lift"),
    }
    assert_eq!(run.state().process(), &stocks);
    assert_eq!(run.state().farm().tank(&tank(3)).unwrap().mass_fg(), 0);
    let retry = run.advance_until(SimTimeNs(28 * HOUR_NS), budget(), &mut Meter(1000));
    assert!(retry.is_complete(), "{:?}", retry.halt);
    assert_eq!(run.state().farm().tank(&tank(3)).unwrap().mass_fg(), 192 * FG_PER_GRAM as u128);
    assert!(run.state().process().holdups[&id("DRUMS")][0].inventory.rows().is_empty());
}

#[test]
fn one_gram_of_missing_drum_capacity_stops_new_conversion_before_fill_completes() {
    let m = Materials::new();
    let mut run = simulation(&m, 2000, 191, vec![]);
    let first = run.advance_until(SimTimeNs(15 * HOUR_NS), budget(), &mut Meter(100_000));
    assert!(first.is_complete(), "{:?}", first.halt);
    let before = (run.digest(), run.head(), run.state().digest());
    let failed = run.advance_until(SimTimeNs(16 * HOUR_NS), budget(), &mut Meter(1000));
    assert!(matches!(failed.halt, Some(AdvanceError::Driver {
        source: DriverError::Process(SettlementError::Flowsheet(RunError::Kernel {
            source: KernelError::Drums(DrumBankError::Capacity { drum: 0, mass_fg, maximum_fg }), ..
        })), ..
    }) if mass_fg == 192 * FG_PER_GRAM && maximum_fg == 191 * FG_PER_GRAM));
    assert!(failed.boundaries.is_empty());
    assert_eq!((run.digest(), run.head(), run.state().digest()), before);
}
