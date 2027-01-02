//! The rule for a refinery's flares as dated data (BD-118.1).

use forl_rulebook::flares::{HEATING_VALUES, Param, heating_value, limits};
use forl_rulebook::{RuleError, day};

#[test]
fn a_flare_keeps_the_rule_from_january_2019_on() {
    let book = limits();
    let now = day(2027, 1, 1);
    let of = |param| book.at(&param, now, now).unwrap().value;
    use Param::*;
    let all = [ZoneBtuScf, DilutionBtuFt2, SlowFtS, FastFtS, SmokeMinutes];
    assert_eq!(all.map(of), [270.0, 22.0, 60.0, 400.0, 5.0]);
    assert_eq!(book.editions().len(), all.len());
    for param in all {
        // Printed in December 2015, and a flare that stood already had three years.
        let early = book.at(&param, day(2018, 6, 1), now).unwrap_err();
        assert_eq!(early, RuleError::NotYetGoverned(param, day(2019, 1, 30)));
        let unknown = book.at(&param, now, day(2015, 11, 30)).unwrap_err();
        assert_eq!(unknown, RuleError::NotYetKnown(param, day(2015, 12, 1)));
    }
}

/// The table's numbers against heats of combustion at 25 °C, kJ/mol with the water as vapor, from formation enthalpies. They guard against a slip of the pen, and
/// hydrogen shows that the rule counts it as it does not burn.
#[test]
fn the_heating_values_are_heats_of_combustion_but_for_hydrogen() {
    // 385.3 cubic feet in a pound-mole of 453.59237 mol, and 1.05505585 kJ in a Btu.
    let btu_scf = |kj_mol: f64| kj_mol / 1.055_055_85 / (385.3 / 453.592_37);
    let [carbon_dioxide, water, sulfur_dioxide] = [-393.51, -241.83, -296.81];
    // Atoms of carbon, hydrogen and sulfur, and the formation enthalpy.
    let gases = [
        ("methane", [1.0, 4.0, 0.0], -74.6),
        ("ethane", [2.0, 6.0, 0.0], -84.0),
        ("ethylene", [2.0, 4.0, 0.0], 52.4),
        ("propane", [3.0, 8.0, 0.0], -104.7),
        ("propylene", [3.0, 6.0, 0.0], 20.0),
        ("n-butane", [4.0, 10.0, 0.0], -125.6),
        ("iso-butane", [4.0, 10.0, 0.0], -134.2),
        ("benzene", [6.0, 6.0, 0.0], 82.9),
        ("hydrogen sulfide", [0.0, 2.0, 1.0], -20.6),
    ];
    for (gas, [carbon, hydrogen, sulfur], formed) in gases {
        let burned = carbon * carbon_dioxide + hydrogen / 2.0 * water + sulfur * sulfur_dioxide;
        let (heat, table) = (btu_scf(formed - burned), heating_value(gas).unwrap());
        assert!((table / heat - 1.0).abs() < 0.02, "{gas}: {heat} {table}");
    }
    let hydrogen = heating_value("hydrogen").unwrap();
    assert!(hydrogen > 4.4 * btu_scf(-water));
    assert_eq!(heating_value("nitrogen"), Some(0.0));
    assert_eq!(heating_value("ammonia"), None);
    let mut names: Vec<_> = HEATING_VALUES.iter().map(|row| row.0).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), HEATING_VALUES.len());
}
