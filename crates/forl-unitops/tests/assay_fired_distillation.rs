//! The complete fuel-to-products example must close independently of its stages.
#[path = "../examples/assay_fired_distillation.rs"]
#[allow(dead_code)]
mod train;

use forl_stream::{MaterialAmount, StreamInventory};
use forl_unitops::network::FlowEnthalpyPort;
use forl_unitops::network::cdu::CduKernelError;
use train::TrainError;

fn nmol(run: &train::TrainRun, component: forl_stream::ComponentIx) -> i128 {
    match run.heater.outlets[1].inventory.rows().get(&component) {
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            i128::from(*umol) * 1000 + i128::from(*carry_nmol)
        }
        None => 0,
        _ => panic!("expected a molecular flue constituent"),
    }
}

#[test]
fn crude_fuel_air_products_and_flue_close_as_one_physical_train() {
    let run = train::run(20).unwrap();
    let kg = 1_000_000_000_000_000_000_i128;
    assert_eq!(
        run.draw_mass_fg,
        [
            0,
            28 * kg / 10,
            0,
            35 * kg / 10,
            42 * kg / 10,
            35 * kg / 10,
            0
        ]
    );
    assert_eq!(run.heater_report.combustion_release_j, 16_000_000);
    assert_eq!(run.heater_report.absorbed_heat_j, 8_400_000);
    assert_eq!(run.heater_report.rejected_heat_j, 7_600_000);
    assert_eq!(run.heater_report.unserved_heat_j, 0);
    assert!((run.heater_report.outlet_temperature_k - 600.0).abs() < 0.001);
    assert_eq!(run.column.heat_into_unit_j, -3_234_000);
    assert_eq!(
        run.heater.heat_into_unit_j + run.column.heat_into_unit_j,
        -10_834_000
    );
    assert_eq!(
        run.heater.outlets[0]
            .flow_enthalpy_on(train::reference())
            .unwrap(),
        8_400_000
    );
    assert_eq!(
        run.heater.outlets[1]
            .flow_enthalpy_on(train::reference())
            .unwrap(),
        -16_000_000
    );
    assert_eq!(
        run.column
            .outlets
            .iter()
            .map(|s| s.flow_enthalpy_on(train::reference()).unwrap())
            .sum::<i64>(),
        5_166_000
    );
    assert_eq!(nmol(&run, train::CH4), 0);
    assert_eq!(nmol(&run, train::CO2), 20_000_000_000);
    assert_eq!(nmol(&run, train::WATER), 40_000_000_000);
    assert_eq!(nmol(&run, train::O2), 0);
    assert_eq!(nmol(&run, train::N2), 150_000_000_000);
    let crude_products: Vec<_> = run
        .column
        .outlets
        .iter()
        .map(|s| s.inventory.clone())
        .collect();
    assert_eq!(
        StreamInventory::mix(&run.layout, &crude_products).unwrap(),
        run.feeds[0].inventory
    );
    let incoming: Vec<_> = run.feeds.iter().map(|s| s.inventory.clone()).collect();
    let mut outgoing = crude_products;
    outgoing.push(run.heater.outlets[1].inventory.clone());
    let incoming = StreamInventory::mix(&run.layout, &incoming)
        .unwrap()
        .elements(&run.layout)
        .unwrap();
    let outgoing = StreamInventory::mix(&run.layout, &outgoing)
        .unwrap()
        .elements(&run.layout)
        .unwrap();
    assert_eq!(incoming, outgoing);
    assert_eq!(run.weights.mass_fg(&incoming).unwrap(), 198 * kg / 10);
    for receipt in run.audits {
        assert_eq!(receipt.energy().residual_j, 0);
    }
}

#[test]
fn fuel_shortage_cannot_supply_undeclared_column_heat() {
    assert!(matches!(
        train::run(8),
        Err(TrainError::Column(CduKernelError::DutyOutsideRange {
            required_j: 366_000,
            allowed_j: [-20_000_000, 0],
        }))
    ));
}

#[test]
fn total_energy_feasibility_does_not_replace_furnace_feed_temperature() {
    assert!(matches!(
        train::run(13),
        Err(TrainError::FurnaceTargetUnmet {
            unserved_j: 600_000
        })
    ));
}

#[test]
fn fuel_changes_actual_flue_and_rejected_heat_while_fixed_product_case_repeats() {
    let minimum = train::run(14).unwrap();
    let excess = train::run(20).unwrap();
    assert_eq!(minimum.column, excess.column);
    assert_eq!(minimum.heater_report.absorbed_heat_j, 8_400_000);
    assert_eq!(minimum.heater_report.rejected_heat_j, 2_800_000);
    assert_eq!(nmol(&minimum, train::O2), 12_000_000_000);
    assert_eq!(nmol(&minimum, train::CO2), 14_000_000_000);
    assert_ne!(minimum.digest, excess.digest);
    let repeat = train::run(20).unwrap();
    assert_eq!(repeat.digest, excess.digest);
    assert_eq!(repeat.heater, excess.heater);
    assert_eq!(repeat.column, excess.column);
}

#[test]
fn fuel_outside_the_declared_case_refuses_before_execution() {
    assert!(matches!(train::run(21), Err(TrainError::InvalidFuel)));
}
