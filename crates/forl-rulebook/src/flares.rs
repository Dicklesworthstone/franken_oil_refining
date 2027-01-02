//! What the rule for refineries asks of a flare: 40 CFR 63.670, in subpart CC of part 63.
//!
//! The numbers and the heats of combustion are data here. `forl_unitops::flare` counts with them. Flares that open stage by stage under pressure have other limits
//! (63.670(e)(2), since 4 April 2024), and they are not in the book.

use crate::day;
use crate::gazette::{NoRule, Proposition};
use forl_types::UtcInstant;

/// Where the numbers stand in print.
pub const SOURCE: &str = "80 FR 75258 of 2015-12-01, 40 CFR 63.670(c) to (f)";

/// The numbers of 63.670, each with the unit in which it is printed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlareLimits {
    /// The least heat in a cubic foot of gas with its steam and premixed air, Btu/scf: (e)(1).
    pub zone_btu_scf: f64,
    /// The least heat for a square foot where air is blown around the flame, Btu/ft²: (f).
    pub dilution_btu_ft2: f64,
    /// Any gas may leave the tip slower than this, ft/s: (d)(1).
    pub slow_ft_s: f64,
    /// None may leave it as fast as this, ft/s: (d)(2).
    pub fast_ft_s: f64,
    /// Minutes of smoke in any two hours: (c).
    pub smoke_minutes: f64,
}

/// What governs at `valid_at`, as somebody could know it at `known_at`. The rule was printed on 1 December 2015. A flare that a refinery already had must keep it since
/// 30 January 2019.
pub fn limits(valid_at: UtcInstant, known_at: UtcInstant) -> Result<FlareLimits, NoRule> {
    let (printed, kept_since) = (day(2015, 12, 1), day(2019, 1, 30));
    if known_at < printed {
        return Err(NoRule::Early(SOURCE.into(), printed));
    }
    if valid_at < kept_since {
        let what = Proposition::new("MACT_CC", "US", "flare-limits");
        return Err(NoRule::Missing(what));
    }
    Ok(FlareLimits {
        zone_btu_scf: 270.0,
        dilution_btu_ft2: 22.0,
        slow_ft_s: 60.0,
        fast_ft_s: 400.0,
        smoke_minutes: 5.0,
    })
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
