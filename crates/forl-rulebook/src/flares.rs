//! What the rule for refineries asks of a flare: 40 CFR 63.670, in subpart CC of part 63.
//!
//! The numbers and the heats of combustion are data here. `forl_unitops::flare` counts with them. Flares that open stage by stage under pressure have other limits
//! (63.670(e)(2), since 4 April 2024), and they are not in the book.

use crate::{Edition, Rulebook, Status, day};

/// The numbers of 63.670, each with the unit in which it is printed.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Param {
    /// The least heat in a cubic foot of gas with its steam and premixed air, Btu/scf: (e)(1).
    ZoneBtuScf,
    /// The least heat for a square foot where air is blown around the flame, Btu/ft²: (f).
    DilutionBtuFt2,
    /// Any gas may leave the tip slower than this, ft/s: (d)(1).
    SlowFtS,
    /// None may leave it as fast as this, ft/s: (d)(2).
    FastFtS,
    /// Minutes of smoke in any two hours: (c).
    SmokeMinutes,
}

/// The rule was printed on 1 December 2015. A flare that a refinery already had must keep it since 30 January 2019.
pub fn limits() -> Rulebook<Param, f64> {
    let rows = [
        (
            Param::ZoneBtuScf,
            270.0,
            "80 FR 75258 of 2015-12-01, 40 CFR 63.670(e)(1)",
        ),
        (
            Param::DilutionBtuFt2,
            22.0,
            "80 FR 75258 of 2015-12-01, 40 CFR 63.670(f)",
        ),
        (
            Param::SlowFtS,
            60.0,
            "80 FR 75258 of 2015-12-01, 40 CFR 63.670(d)(1)",
        ),
        (
            Param::FastFtS,
            400.0,
            "80 FR 75258 of 2015-12-01, 40 CFR 63.670(d)(2)",
        ),
        (
            Param::SmokeMinutes,
            5.0,
            "80 FR 75258 of 2015-12-01, 40 CFR 63.670(c)",
        ),
    ];
    let editions = rows.map(|(param, value, source)| Edition {
        param,
        value,
        published: day(2015, 12, 1),
        governs_from: day(2019, 1, 30),
        status: Status::Final,
        source,
    });
    Rulebook::new(editions).expect("five rows with a source, no two alike")
}

/// The heat that a cubic foot of each gas gives, Btu/scf, its water leaving as vapor: table 12 of the same subpart. Hydrogen really gives 274. The rule counts
/// it with 1,212, because it burns well even where it is thin.
pub const HEATING_VALUES: [(&str, f64); 25] = [
    ("acetylene", 1_404.0),
    ("benzene", 3_591.0),
    ("1,2-butadiene", 2_794.0),
    ("1,3-butadiene", 2_690.0),
    ("iso-butane", 2_957.0),
    ("n-butane", 2_968.0),
    ("cis-butene", 2_830.0),
    ("iso-butene", 2_928.0),
    ("trans-butene", 2_826.0),
    ("carbon dioxide", 0.0),
    ("carbon monoxide", 316.0),
    ("cyclopropane", 2_185.0),
    ("ethane", 1_595.0),
    ("ethylene", 1_477.0),
    ("hydrogen", 1_212.0),
    ("hydrogen sulfide", 587.0),
    ("methane", 896.0),
    ("methyl-acetylene", 2_088.0),
    ("nitrogen", 0.0),
    ("oxygen", 0.0),
    ("pentane and heavier", 3_655.0),
    ("propadiene", 2_066.0),
    ("propane", 2_281.0),
    ("propylene", 2_150.0),
    ("water", 0.0),
];

/// What table 12 gives a gas of this name. `None`: the table does not have it, and the rule then takes any published value (63.670(l)(1)).
pub fn heating_value(gas: &str) -> Option<f64> {
    let row = HEATING_VALUES.iter().find(|row| row.0 == gas);
    row.map(|row| row.1)
}
