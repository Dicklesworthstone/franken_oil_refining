//! A vapor that a machine pushes to a higher pressure (RC-33.74).
use forl_thermo_bridge::gas::GasError;
use forl_thermo_bridge::hydrocarbons::{Hydrocarbons, MACHINE_PA, Vapor};
use forl_thermo_bridge::records::GAS_CONSTANT;

/// A hydrogen that a hydrocracker sends around, a cracker's gas, and air.
fn gases() -> [(Hydrocarbons, Vec<f64>, [f64; 3]); 3] {
    let known = |names: &[&str]| Hydrocarbons::with_cuts(names, &[]).unwrap();
    [
        (
            known(&["hydrogen", "methane", "ethane", "propane", "nitrogen"]),
            vec![0.922, 0.049, 0.018, 0.004, 0.007],
            [318.0, 11.87e6, 13.53e6],
        ),
        (
            known(&["hydrogen", "methane", "propylene", "isobutane"]),
            vec![0.2, 0.3, 0.3, 0.2],
            [311.0, 0.34e6, 1.24e6],
        ),
        (
            known(&["nitrogen", "oxygen"]),
            vec![0.79, 0.21],
            [293.15, 101_325.0, 331_325.0],
        ),
    ]
}

fn near(what: &str, one: f64, other: f64, allowed: f64) {
    assert!((one - other).abs() < allowed, "{what}: {one} and {other}");
}

/// The way over the entropy and the way over the volume know nothing of each other. FrankenSim's heat, volume and entropy belong together if both end
/// in the same state.
#[test]
fn without_losses_both_ways_end_in_the_same_state() {
    for (gas, shares, [kelvin, low, high]) in gases() {
        let before = gas.vapor(kelvin, low, &shares).unwrap();
        let by_entropy = gas.raised_without_loss(&before, high, &shares).unwrap();
        let by_volume = gas.raised(&before, high, &shares, 1.0).unwrap();
        let gain = by_entropy.j_mol - before.j_mol;
        println!(
            "{kelvin} K, {low} to {high} Pa: {} and {} K, {gain} J/mol",
            by_entropy.kelvin, by_volume.kelvin
        );
        near("K", by_volume.kelvin, by_entropy.kelvin, 1e-6);
        near("J/mol", by_volume.j_mol, by_entropy.j_mol, 1e-7 * gain);
        near(
            "entropy",
            gas.entropy_gain(&before, &by_entropy, &shares),
            0.0,
            1e-9,
        );
    }
}

/// A loss in every small step: three machines behind each other with the same efficiency are one machine, and no step along the pressure is too long.
#[test]
fn a_machine_cut_in_three_gives_the_same_state() {
    for (gas, shares, [kelvin, low, high]) in gases() {
        let before = gas.vapor(kelvin, low, &shares).unwrap();
        let whole = gas.raised(&before, high, &shares, 0.74).unwrap();
        let ideal = gas.raised_without_loss(&before, high, &shares).unwrap();
        let mut now = before;
        for part in [0.23, 0.61, 1.0] {
            let pascal = if part == 1.0 {
                high
            } else {
                low * (high / low).powf(part)
            };
            now = gas.raised(&now, pascal, &shares, 0.74).unwrap();
        }
        let gain = whole.j_mol - before.j_mol;
        near("J/mol", now.j_mol, whole.j_mol, 1e-8 * gain);
        // What a loss turns into heat drives the gas apart: the work is more than the ideal, and more than the ideal over the efficiency.
        assert!(gain > (ideal.j_mol - before.j_mol) / 0.74);
        assert!(gas.entropy_gain(&before, &whole, &shares) > 0.0);
    }
}

/// Air a little above the atmosphere's pressure behaves as the law of ideal gases says, with the heat capacity between both temperatures.
#[test]
fn thin_air_follows_the_ideal_law() {
    let (gas, shares, _) = gases()[2].clone();
    let before = gas.vapor(300.0, 100_000.0, &shares).unwrap();
    let behind = gas.raised(&before, 140_000.0, &shares, 0.8).unwrap();
    let ideal = |kelvin| gas.ideal_j_mol(kelvin, &shares).unwrap();
    let heat = (ideal(behind.kelvin) - ideal(300.0)) / (behind.kelvin - 300.0);
    let law = 300.0 * 1.4_f64.powf(GAS_CONSTANT / heat / 0.8);
    near("K", behind.kelvin, law, 0.05);
}

#[test]
fn what_no_machine_does_is_refused() {
    let (gas, shares, [kelvin, low, high]) = gases()[0].clone();
    let before = gas.vapor(kelvin, low, &shares).unwrap();
    let refused = |found: Result<Vapor, GasError>, name: &str| match found {
        Err(GasError::OutsideDomain { variable, .. }) => assert_eq!(variable, name),
        other => panic!("{name}: {other:?}"),
    };
    refused(gas.raised(&before, low, &shares, 0.8), "pressure_behind_pa");
    refused(
        gas.raised_without_loss(&before, 0.9 * low, &shares),
        "pressure_behind_pa",
    );
    refused(
        gas.raised(&before, 2.0 * MACHINE_PA[1], &shares, 0.8),
        "pressure_pa",
    );
    refused(gas.raised(&before, high, &shares, 1.01), "efficiency");
    refused(gas.raised(&before, high, &shares, 0.0), "efficiency");
    refused(gas.vapor(700.0, low, &shares), "temperature_k");
    refused(gas.vapor(kelvin, f64::NAN, &shares), "pressure_pa");
    // From one bar to two hundred at once, the gas leaves the range of temperatures.
    let thin = gas.vapor(kelvin, 1e5, &shares).unwrap();
    refused(gas.raised(&thin, 2e7, &shares, 0.8), "temperature_k");
}
