//! Multi-interval regression of actual tank inventories feeding the native cut kernel.
#[allow(dead_code)]
#[path = "../examples/tank_dispatch.rs"]
mod demo;

use demo::{BENZENE, Controls, DispatchError, DispatchScenario, HEAVY, HOUR_NS, LIGHT, WATER};
use forl_balance::IntegerApportioner;
use forl_stream::{ComponentIx, MaterialAmount, StreamInventory, TraceAccount};
use forl_tankage::{DrawFraction, MovementError, MovementKind, TankContents, TankError};
use forl_types::SimTimeNs;
use forl_unitops::cdu::Draw;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Eq, PartialEq, Ord, PartialOrd)]
enum Column {
    Species(ComponentIx),
    Bulk(ComponentIx, usize),
    Ash(ComponentIx),
    Trace(TraceAccount),
}

/// Independent column addition: does not call tankage, stream mixing, the
/// apportioner or the process audit. Signed molecular carries are counted once.
fn columns<'a>(streams: impl IntoIterator<Item = &'a StreamInventory>) -> BTreeMap<Column, i128> {
    let mut result = BTreeMap::new();
    for stream in streams {
        for (&ix, &amount) in stream.rows() {
            match amount {
                MaterialAmount::Species { umol, carry_nmol } => {
                    *result.entry(Column::Species(ix)).or_default() +=
                        i128::from(umol) * 1000 + i128::from(carry_nmol);
                }
                MaterialAmount::Attributed { bulk_umol, ash_ug } => {
                    for (column, amount) in bulk_umol.into_iter().enumerate() {
                        *result.entry(Column::Bulk(ix, column)).or_default() += i128::from(amount);
                    }
                    *result.entry(Column::Ash(ix)).or_default() += i128::from(ash_ug);
                }
            }
        }
        for (&account, &amount) in stream.traces() {
            *result.entry(Column::Trace(account)).or_default() += i128::from(amount);
        }
    }
    result.retain(|_, amount| *amount != 0);
    result
}

/// Formula projection for these explicitly declared fixture species and traces,
/// independent of StreamInventory::elements and the molecular audit.
fn atoms<'a>(streams: impl IntoIterator<Item = &'a StreamInventory>) -> ([i128; 119], i128) {
    let mut atoms = [0; 119];
    let mut ash = 0;
    for stream in streams {
        for (&ix, &amount) in stream.rows() {
            match amount {
                MaterialAmount::Species { umol, carry_nmol } => {
                    let nmol = i128::from(umol) * 1000 + i128::from(carry_nmol);
                    if ix == WATER {
                        atoms[1] += 2 * nmol;
                        atoms[8] += nmol;
                    } else if ix == BENZENE {
                        atoms[1] += 6 * nmol;
                        atoms[6] += 6 * nmol;
                    } else {
                        panic!("unexpected fixture molecule");
                    }
                }
                MaterialAmount::Attributed { bulk_umol, ash_ug } => {
                    for (z, amount) in [6, 1, 16, 7, 8, 28, 23].into_iter().zip(bulk_umol) {
                        atoms[z] += i128::from(amount) * 1000;
                    }
                    ash += i128::from(ash_ug);
                }
            }
        }
        for (&account, &amount) in stream.traces() {
            let amount = i128::from(amount);
            match account {
                TraceAccount::OrganicChlorine(_) => atoms[17] += amount,
                TraceAccount::SodiumChloride => {
                    atoms[11] += amount;
                    atoms[17] += amount;
                }
                TraceAccount::Mercury => atoms[80] += amount,
                _ => panic!("unexpected fixture trace"),
            }
        }
    }
    (atoms, ash)
}

fn assert_closes(scenario: &DispatchScenario<'_>) {
    let stock = scenario.inventories();
    assert_eq!(columns(&scenario.cargos), columns(&stock));
    assert_eq!(atoms(&scenario.cargos), atoms(&stock));
    for boundary in &scenario.boundaries {
        assert_eq!(
            columns(boundary.inflows.iter().chain(&boundary.before)),
            columns(&boundary.after)
        );
        assert_eq!(
            atoms(boundary.inflows.iter().chain(&boundary.before)),
            atoms(&boundary.after)
        );
    }
    for dispatch in &scenario.dispatches {
        assert_eq!(
            columns(std::slice::from_ref(&dispatch.feed)),
            columns(&dispatch.products)
        );
        assert_eq!(
            atoms(std::slice::from_ref(&dispatch.feed)),
            atoms(&dispatch.products)
        );
    }
}

fn half() -> DrawFraction {
    DrawFraction::new(1, 1).unwrap()
}

fn finish(scenario: &mut DispatchScenario<'_>) {
    scenario
        .transfer_to_charge(SimTimeNs(HOUR_NS), half())
        .unwrap();
    scenario.charge(SimTimeNs(2 * HOUR_NS), half()).unwrap();
    scenario.charge(SimTimeNs(3 * HOUR_NS), half()).unwrap();
    scenario
        .transfer_to_charge(SimTimeNs(4 * HOUR_NS), half())
        .unwrap();
    scenario
        .charge(SimTimeNs(5 * HOUR_NS), DrawFraction::new(2, 1).unwrap())
        .unwrap();
}

#[test]
fn several_actual_dispatch_intervals_match_the_independent_material_answer() {
    let (layout, weights) = demo::context();
    let scenario = demo::run(&layout, &weights, Controls::default()).unwrap();
    assert_eq!(scenario.dispatches.len(), 3);
    assert_eq!(scenario.boundaries.len(), 6);
    assert_eq!(scenario.movements.len(), 18);
    assert_eq!(
        columns(&scenario.cargos)[&Column::Species(WATER)],
        200_000_160
    );
    assert_eq!(
        columns(&scenario.cargos)[&Column::Species(BENZENE)],
        160_000_080
    );
    assert_eq!(
        scenario
            .dispatches
            .iter()
            .map(|d| d.closure.material.feed_mass_fg)
            .collect::<Vec<_>>(),
        [
            12_007_443_980_000_000,
            6_003_721_990_000_000,
            12_007_443_980_000_000
        ]
    );
    let expected_mass_fg = [
        12_007_443_980_000_000,
        6_003_721_990_000_000,
        14_802_398_855_000_000,
        4_992_109_045_000_000,
        7_974_013_250_000_000,
        2_250_088_800_000_000,
    ];
    for (id, expected) in scenario.ids.all().into_iter().zip(expected_mass_fg) {
        assert_eq!(scenario.farm.tank(id).unwrap().mass_fg(), expected);
    }
    assert_eq!(
        expected_mass_fg.into_iter().sum::<u128>(),
        48_029_775_920_000_000
    );
    let naphtha = scenario
        .farm
        .tank(&scenario.ids.naphtha)
        .unwrap()
        .inventory();
    assert_eq!(
        naphtha.rows()[&LIGHT],
        MaterialAmount::Attributed {
            bulk_umol: [468_750, 937_500, 11_250, 5625, 0, 8, 12],
            ash_ug: 57,
        }
    );
    assert_eq!(naphtha.traces()[&TraceAccount::OrganicChlorine(LIGHT)], 113);
    let residue = scenario
        .farm
        .tank(&scenario.ids.residue)
        .unwrap()
        .inventory();
    assert_eq!(
        residue.rows()[&HEAVY],
        MaterialAmount::Attributed {
            bulk_umol: [468_750, 703_125, 37_500, 18_750, 11_250, 22, 37],
            ash_ug: 168,
        }
    );
    assert_eq!(residue.traces()[&TraceAccount::Mercury], 150);
    let (total, ash) = atoms(scenario.inventories().iter());
    for (z, &amount) in total.iter().enumerate() {
        assert_eq!(
            amount,
            match z {
                1 => 4_860_000_800,
                6 => 2_960_000_480,
                7 => 52_000_000,
                8 => 224_000_160,
                11 => 2400,
                16 => 104_000_000,
                17 => 2960,
                23 => 104_000,
                28 => 64_000,
                80 => 240,
                _ => 0,
            },
            "atomic number {z}"
        );
    }
    assert_eq!(ash, 480);
    // Opening empty tanks and receiving cargo is real accumulation, not an
    // extra outflow. Later transfers/rundowns have zero external feed mass.
    assert_eq!(
        scenario.boundaries[0].closure.material.feed_mass_fg,
        48_029_775_920_000_000
    );
    assert!(
        scenario.boundaries[1..]
            .iter()
            .all(|b| b.closure.material.feed_mass_fg == 0)
    );
    assert_closes(&scenario);
}

#[test]
fn crude_origins_reach_actual_unit_charges_and_never_become_product_cohorts() {
    let (layout, weights) = demo::context();
    let scenario = demo::run(&layout, &weights, Controls::default()).unwrap();
    let origins = demo::origin_ids();
    assert_ne!(origins[0], origins[1]);
    for id in [&scenario.ids.crude, &scenario.ids.charge] {
        let tank = scenario.farm.tank(id).unwrap();
        let carried = tank.origins().unwrap();
        assert_eq!(carried.entries().len(), 2);
        assert_eq!(carried.residual_fg(), 0);
        assert_eq!(carried.total_fg(), i128::try_from(tank.mass_fg()).unwrap());
        assert!(
            origins
                .iter()
                .all(|origin| carried.entries().iter().any(|row| &row.0 == origin))
        );
    }
    for dispatch in &scenario.dispatches {
        assert_eq!(dispatch.feed_origins.entries().len(), 2);
        dispatch
            .feed_origins
            .check_mass(&dispatch.feed, &layout, &weights)
            .unwrap();
    }
    assert_eq!(
        scenario
            .farm
            .tank(&scenario.ids.crude)
            .unwrap()
            .generation(),
        1
    );
    assert_eq!(
        scenario
            .farm
            .tank(&scenario.ids.charge)
            .unwrap()
            .generation(),
        2
    );
    for id in [
        &scenario.ids.naphtha,
        &scenario.ids.diesel,
        &scenario.ids.residue,
        &scenario.ids.sour_water,
    ] {
        let tank = scenario.farm.tank(id).unwrap();
        assert!(tank.origins().is_none());
        assert_eq!(tank.generation(), 3);
        assert!(tank.coverage().is_none()); // No product-release authorization is manufactured.
    }
    assert_closes(&scenario);
}

#[test]
fn receipt_chain_binds_actual_withdrawals_rundowns_and_allocator_evidence() {
    let (layout, weights) = demo::context();
    let scenario = demo::run(&layout, &weights, Controls::default()).unwrap();
    for pair in scenario.movements.windows(2) {
        assert_eq!(pair[0].after_farm_digest(), pair[1].before_farm_digest());
    }
    assert_eq!(
        scenario.movements.last().unwrap().after_farm_digest(),
        scenario.farm.digest()
    );
    assert_eq!(
        scenario
            .movements
            .iter()
            .map(|m| m.digest())
            .collect::<BTreeSet<_>>()
            .len(),
        18
    );
    for dispatch in &scenario.dispatches {
        let withdrawal = scenario
            .movements
            .iter()
            .find(|m| m.digest() == dispatch.withdrawal)
            .unwrap();
        assert_eq!(withdrawal.kind(), MovementKind::Withdraw);
        assert_eq!(withdrawal.material_digest(), dispatch.feed.digest());
        assert_eq!(
            withdrawal.moved_contents_digest(),
            Some(
                TankContents::tracked(dispatch.feed.clone(), dispatch.feed_origins.clone())
                    .digest()
            )
        );
        assert_eq!(withdrawal.source(), Some(&scenario.ids.charge));
        assert_eq!(withdrawal.at(), dispatch.at);
        assert_eq!(
            withdrawal.moved_mass_fg(),
            u128::try_from(dispatch.closure.material.feed_mass_fg).unwrap()
        );
        for (&digest, draw) in dispatch.rundowns.iter().zip([
            Draw::Naphtha,
            Draw::Diesel,
            Draw::AtmosphericResidue,
            Draw::SourWater,
        ]) {
            let rundown = scenario
                .movements
                .iter()
                .find(|m| m.digest() == digest)
                .unwrap();
            assert_eq!(rundown.kind(), MovementKind::Receive);
            assert_eq!(
                rundown.material_digest(),
                dispatch.products[draw as usize].digest()
            );
            assert_eq!(
                rundown.input_digests(),
                &[dispatch.products[draw as usize].digest()]
            );
        }
        assert!(!dispatch.material_apportionments.is_empty());
        assert!(!dispatch.origin_apportionments.is_empty());
        for draw in [Draw::OffGas, Draw::Kerosene, Draw::AtmosphericGasOil] {
            assert!(dispatch.products[draw as usize].rows().is_empty());
            assert!(dispatch.products[draw as usize].traces().is_empty());
        }
    }
    for boundary in &scenario.boundaries[1..] {
        assert!(!boundary.apportionments.is_empty());
    }
    assert_closes(&scenario);
}

#[test]
fn last_rundown_overfill_rolls_back_the_feed_and_earlier_product_receipts() {
    let (layout, weights) = demo::context();
    let control = Controls {
        sour_water_capacity_mg: 800,
        ..Controls::default()
    };
    let mut scenario = DispatchScenario::load(&layout, &weights, control, false).unwrap();
    scenario
        .transfer_to_charge(SimTimeNs(HOUR_NS), half())
        .unwrap();
    let before = scenario.farm.digest();
    let log_lengths = (
        scenario.movements.len(),
        scenario.boundaries.len(),
        scenario.dispatches.len(),
    );
    let error = scenario.charge(SimTimeNs(2 * HOUR_NS), half()).unwrap_err();
    assert_eq!(error.refusal_code(), Some(111));
    assert!(
        matches!(&error, DispatchError::Tank(TankError::MaximumMassExceeded {
        tank, actual_fg: 900_035_520_000_000, maximum_fg: 800_000_000_000_000,
    }) if tank == &scenario.ids.sour_water)
    );
    assert_eq!(scenario.farm.digest(), before);
    assert_eq!(
        (
            scenario.movements.len(),
            scenario.boundaries.len(),
            scenario.dispatches.len()
        ),
        log_lengths
    );
    for id in [
        &scenario.ids.naphtha,
        &scenario.ids.diesel,
        &scenario.ids.residue,
        &scenario.ids.sour_water,
    ] {
        let tank = scenario.farm.tank(id).unwrap();
        assert_eq!(tank.mass_fg(), 0);
        assert_eq!(tank.generation(), 0);
    }
    // Same timestamp and IDs can now admit a smaller real charge. A control
    // which never attempted the rejected operation has exactly the same state.
    let quarter = DrawFraction::new(1, 3).unwrap();
    scenario.charge(SimTimeNs(2 * HOUR_NS), quarter).unwrap();
    let mut control_run = DispatchScenario::load(&layout, &weights, control, false).unwrap();
    control_run
        .transfer_to_charge(SimTimeNs(HOUR_NS), half())
        .unwrap();
    control_run.charge(SimTimeNs(2 * HOUR_NS), quarter).unwrap();
    assert_eq!(scenario.farm.digest(), control_run.farm.digest());
    assert_eq!(
        scenario.dispatches[0].digest,
        control_run.dispatches[0].digest
    );
    assert_closes(&scenario);
}

#[test]
fn accumulated_product_storage_constrains_the_next_process_feed() {
    let (layout, weights) = demo::context();
    let control = Controls {
        naphtha_capacity_mg: 8000,
        ..Controls::default()
    };
    let mut scenario = DispatchScenario::load(&layout, &weights, control, false).unwrap();
    scenario
        .transfer_to_charge(SimTimeNs(HOUR_NS), half())
        .unwrap();
    scenario.charge(SimTimeNs(2 * HOUR_NS), half()).unwrap();
    let before = scenario.farm.digest();
    let error = scenario.charge(SimTimeNs(3 * HOUR_NS), half()).unwrap_err();
    assert_eq!(error.refusal_code(), Some(111));
    assert!(
        matches!(&error, DispatchError::Tank(TankError::MaximumMassExceeded {
        tank, actual_fg: 8_881_440_720_000_000, maximum_fg: 8_000_000_000_000_000,
    }) if tank == &scenario.ids.naphtha)
    );
    assert_eq!(scenario.farm.digest(), before);
    assert_eq!(scenario.dispatches.len(), 1);
    assert_eq!(
        scenario
            .farm
            .tank(&scenario.ids.charge)
            .unwrap()
            .generation(),
        1
    );
    scenario
        .charge(SimTimeNs(3 * HOUR_NS), DrawFraction::new(1, 3).unwrap())
        .unwrap();
    assert_eq!(scenario.dispatches.len(), 2);
    assert!(scenario.dispatches[1].closure.material.feed_mass_fg < 6_003_721_990_000_000);
    assert!(scenario.farm.tank(&scenario.ids.naphtha).unwrap().mass_fg() < 8_000_000_000_000_000);
    assert_closes(&scenario);
}

#[test]
fn heel_and_segregation_refusals_preserve_a_subsequent_honest_dispatch() {
    let (layout, weights) = demo::context();
    let mut scenario =
        DispatchScenario::load(&layout, &weights, Controls::default(), false).unwrap();
    scenario
        .transfer_to_charge(SimTimeNs(HOUR_NS), half())
        .unwrap();
    let before = scenario.farm.digest();
    let error = scenario
        .charge(SimTimeNs(2 * HOUR_NS), DrawFraction::new(1, 0).unwrap())
        .unwrap_err();
    assert_eq!(error.refusal_code(), Some(111));
    assert!(
        matches!(&error, DispatchError::Movement(MovementError::Tank(TankError::BelowWithdrawalFloor {
        tank, remaining_fg: 0, minimum_fg: 500_000_000_000_000,
    })) if tank == &scenario.ids.charge)
    );
    assert_eq!(scenario.farm.digest(), before);
    let error = scenario
        .farm
        .transfer(
            &scenario.ids.crude,
            &scenario.ids.naphtha,
            SimTimeNs(2 * HOUR_NS),
            half(),
            &IntegerApportioner,
        )
        .unwrap_err();
    assert!(matches!(
        error,
        MovementError::Tank(TankError::ForbiddenSegregation { .. })
    ));
    assert_eq!(scenario.farm.digest(), before);
    scenario.charge(SimTimeNs(2 * HOUR_NS), half()).unwrap();
    assert_eq!(
        scenario.dispatches[0].closure.material.feed_mass_fg,
        12_007_443_980_000_000
    );
    assert_eq!(
        scenario
            .farm
            .tank(&scenario.ids.charge)
            .unwrap()
            .generation(),
        1
    );
    assert_closes(&scenario);
}

#[test]
fn replay_and_permuted_simultaneous_cargos_are_identical_but_capacity_is_bound() {
    let (layout, weights) = demo::context();
    let first = demo::run(&layout, &weights, Controls::default()).unwrap();
    let repeated = demo::run(&layout, &weights, Controls::default()).unwrap();
    let mut permuted =
        DispatchScenario::load(&layout, &weights, Controls::default(), true).unwrap();
    finish(&mut permuted);
    for replay in [&repeated, &permuted] {
        assert_eq!(first.farm.digest(), replay.farm.digest());
        assert_eq!(first.movements, replay.movements);
        assert_eq!(
            first
                .dispatches
                .iter()
                .map(|d| d.digest)
                .collect::<Vec<_>>(),
            replay
                .dispatches
                .iter()
                .map(|d| d.digest)
                .collect::<Vec<_>>()
        );
        assert_eq!(
            first
                .boundaries
                .iter()
                .map(|b| b.digest)
                .collect::<Vec<_>>(),
            replay
                .boundaries
                .iter()
                .map(|b| b.digest)
                .collect::<Vec<_>>()
        );
        assert_closes(replay);
    }
    let larger = demo::run(
        &layout,
        &weights,
        Controls {
            naphtha_capacity_mg: 30_000,
            ..Controls::default()
        },
    )
    .unwrap();
    assert_eq!(first.inventories(), larger.inventories());
    assert_ne!(
        first.farm.configuration_digest(),
        larger.farm.configuration_digest()
    );
    assert_ne!(first.dispatches[0].digest, larger.dispatches[0].digest);
    assert_ne!(
        first.boundaries.last().unwrap().digest,
        larger.boundaries.last().unwrap().digest
    );
    assert_closes(&larger);
}
