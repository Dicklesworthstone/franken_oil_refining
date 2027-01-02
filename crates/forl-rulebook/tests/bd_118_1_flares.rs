//! The rule for a refinery's flares as dated data (BD-118.1).

use forl_rulebook::day;
use forl_rulebook::flares::{HEATING_VALUES, heating_value, limits};
use forl_types::{Refusal, UtcInstant};

#[test]
fn a_flare_keeps_the_rule_from_january_2019_on() {
    let now = day(2027, 1, 1);
    let rule = limits(now, now).unwrap();
    assert_eq!(
        [
            rule.zone_btu_scf,
            rule.dilution_btu_ft2,
            rule.slow_ft_s,
            rule.fast_ft_s,
            rule.smoke_minutes
        ],
        [270.0, 22.0, 60.0, 400.0, 5.0]
    );
    // Printed in December 2015, and a flare that stood already had three years.
    let (printed, kept_since) = (day(2015, 12, 1), day(2019, 1, 30));
    assert_eq!(limits(kept_since, printed), Ok(rule));
    let code = |valid_at, known_at| {
        let why = limits(valid_at, known_at).unwrap_err();
        Refusal::try_from(&why).unwrap().code().value()
    };
    let before = |at: UtcInstant| UtcInstant(at.0 - 1);
    assert_eq!(code(before(kept_since), now), 812);
    assert_eq!(code(now, before(printed)), 510);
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
