//! Does the refinery's flare burn well what it gets? It is held against the rule for refineries in the United States (BD-118.1; 40 CFR 63.670).
//!
//! Nobody prints the flare of an invented refinery. This one has the tip of a flare that was measured, Marathon's in Detroit: as wide as a hole of 16 inches, and never
//! with less than 600 lb of steam an hour. A large release does not feel that steam. A small one is thinned by it until it may burn badly, and then natural gas has to
//! burn along.
//!
//! What a flare burns in its usual standby is not counted, nor its pilots. How much gas it can burn without smoke is not printed for that tip.
//!
//! numbers: published (`flare/detroit-cp` in tests/fixtures/plant/figures.tsv, and the rule in `forl_rulebook::flares`)

use super::choice::Refusal;
use super::site::refinery::plant::plant;
use super::site::refinery::{CH4, CO, CO2, H2, H2S, N2, O2, WATER, grams};
use forl_flowsheet::network::{ComponentIx, ProcessStream};
use forl_rulebook::day;
use forl_rulebook::flares::{self, Param};
use forl_unitops::flare::{
    BLOCK, Block, Flare, FlareError, Gas, HeatingValues, Limits, Minute, SCF_LB_MOL,
};

/// The names that the rule's table has for the refinery's gases.
const NAMES: [(ComponentIx, &str); 8] = [
    (H2, "hydrogen"),
    (CH4, "methane"),
    (CO, "carbon monoxide"),
    (CO2, "carbon dioxide"),
    (WATER, "water"),
    (N2, "nitrogen"),
    (H2S, "hydrogen sulfide"),
    (O2, "oxygen"),
];
/// Kilograms in a pound. numbers: exact
const POUND_KG: f64 = 0.453_592_37;
const MINUTES: f64 = 60.0;
/// So much more gas than what is just enough, so that the last digit does not decide. numbers: solver
const A_HAIR: f64 = 1.0 + 1e-9;

/// The rule as it stood on the day on which it was read.
pub fn limits() -> Limits {
    let book = flares::limits();
    let read = day(2026, 12, 1);
    let of = |param| {
        let edition = book.at(&param, read, read);
        edition.expect("in force since 2019").value
    };
    Limits {
        zone_btu_scf: Some(of(Param::ZoneBtuScf)),
        dilution_btu_ft2: Some(of(Param::DilutionBtuFt2)),
        tip_ft_s: Some([of(Param::SlowFtS), of(Param::FastFtS)]),
        smoke_minutes: Some(of(Param::SmokeMinutes)),
    }
}

/// The flare with the tip of Detroit's.
pub fn flare() -> Flare {
    let radius_ft = plant("flare/detroit-cp", "effective_diameter") / 2.0 / 12.0;
    let area = std::f64::consts::PI * radius_ft * radius_ft;
    Flare::new(area, None, limits()).expect("the tip of a flare that stands")
}

/// What an hour of these streams is for a flare.
///
/// # Errors
///
/// A gas that is not among the names here, such as the vapor of an oil (106).
pub fn gas(streams: &[&ProcessStream]) -> Result<Gas, Refusal> {
    let values = NAMES.map(|(ix, name)| {
        let value = flares::heating_value(name);
        (ix, value.expect("the table has the gases named here"))
    });
    let values = HeatingValues::new(values).map_err(refused)?;
    let each = streams.iter().map(|one| Gas::of(&one.inventory, &values));
    let all: Vec<_> = each.collect::<Result<_, _>>().map_err(refused)?;
    Ok(all.into_iter().fold(Gas::default(), |sum, one| sum + one))
}

fn refused(error: FlareError) -> Refusal {
    (error.refusal_code(), error.to_string())
}

/// Kilograms in an hour of a molecule with these atoms, from its cubic feet in a minute.
fn kg_h(scf_min: f64, atoms: &[(u8, u16)]) -> f64 {
    scf_min * MINUTES / SCF_LB_MOL * grams(atoms) * POUND_KG
}

/// A gas that the flare burns for a quarter of an hour and longer, always as much of it, with the least steam that the tip may get.
#[derive(Clone, Debug)]
pub struct Release {
    /// What comes in a minute.
    pub gas: Gas,
    pub steam_scf: f64,
    /// Natural gas in a minute, counted as methane, without which the rule would be broken. Zero if it is kept anyway.
    pub along_scf: f64,
    /// A quarter of an hour of the gas with that steam, and of both gases with it.
    pub alone: Block,
    pub mended: Block,
}

impl Release {
    pub fn of(hour: Gas) -> Result<Self, Refusal> {
        let gas = hour.times(1.0 / MINUTES);
        let steam_lb_h = plant("flare/detroit-cp", "least_steam");
        let steam_lb_mol = steam_lb_h / MINUTES / grams(&[(1, 2), (8, 1)]);
        let steam_scf = steam_lb_mol * SCF_LB_MOL;
        let methane = flares::heating_value("methane").expect("the table has methane");
        let least = limits().zone_btu_scf.expect("the book has that limit");
        let along_scf = gas.supplement_scf(steam_scf, methane, least);
        let along_scf = along_scf.expect("methane has more heat than the limit") * A_HAIR;
        let along = Gas {
            scf: 1.0,
            btu: methane,
        };
        let quarter = |vent: Gas| {
            let minute = Minute {
                vent,
                steam_scf,
                ..Minute::default()
            };
            let blocks = flare().judge(&[minute; BLOCK]).map_err(refused)?;
            Ok(blocks.into_iter().next().expect("fifteen minutes"))
        };
        Ok(Self {
            gas,
            steam_scf,
            along_scf,
            alone: quarter(gas)?,
            mended: quarter(gas + along.times(along_scf))?,
        })
    }

    /// Kilograms of natural gas in an hour that have to burn along.
    pub fn along_kg_h(&self) -> f64 {
        kg_h(self.along_scf, &[(1, 4), (6, 1)])
    }

    /// Kilograms of steam in an hour.
    pub fn steam_kg_h(&self) -> f64 {
        kg_h(self.steam_scf, &[(1, 2), (8, 1)])
    }
}
