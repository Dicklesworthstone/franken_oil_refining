//! How much coke a cracker burns: as much as its own heat balance asks for (RC-33.60).
//!
//! A cracker has no other fuel than its coke. The balance goes around riser and regenerator together, so neither the catalyst nor the heat that coke carries
//! from one to the other appears in it:
//!
//! ```text
//! oil (liquid) + steam + air ─► gas, cracked oils and steam at the riser's outlet + flue gas
//! ```
//!
//! Gases have the heats of formation of their records. Oils and coke have those that belong to their heating value by the law of Channiwala and Parikh. That
//! law is linear in the elements, so the oils cancel where every element closes, and what cracking takes would come from the gases alone.
//!
//! **That alone is not enough.** On 35 dated runs of the cracker in Burgas the coke comes out 15.6 in 100 off, where 10 were allowed, nearly always too low.
//! The heat of cracking is 334 kJ/kg where the plant's own balance says 531. So the cracked oils get [`MORE_J_KG`], one number fitted to those runs. With it
//!
//! - each run's coke is foretold within 2.5 in 100 from the other 34 (a copy of their median: 4.1),
//! - a second plant's coke is foretold as 5.43 wt% where its six balances average 5.80 (a copy of the first plant: 5.02; without the number: 4.41).
//!
//! The coke is right then, and the heat of cracking is not: 644 kJ/kg on average, 24 in 100 off and above the plant's figure in every run. So the number also
//! holds what the other heats of this balance miss.
//!
//! **What the number is, nobody has shown.** It is 1 in 100 of an oil's heating value, and the law's authors give 1.45 in 100 as its average error. Cracked
//! oils are full of olefins and aromatics, so chemistry may explain it. A heat sink that the plant's papers do not name would look the same.
//!
//! `tests/cracker_unit.rs` has the scores.

use super::regenerator::{FlueGas, OXYGEN_IN_AIR, Regenerator};
use crate::coker::{Elements, GasPart, gas};
use forl_unitops::crude::cuts;
use forl_unitops::network::gas::{GasData, GasError};
use forl_unitops::network::records::{
    HeatRecord, bound_in_fuel, butane, cis_2_butene, hydrogen_sulfide, isobutane, isobutene,
    pentene, propylene, trans_2_butene,
};

/// J that a kilogram of gasoline or cycle oil holds beyond the law of Channiwala and Parikh. The runs ask for 316 to 512 kJ.
/// numbers: fitted (median of 35 runs of the cracker in Burgas, Stratiev and others 2023)
pub const MORE_J_KG: f64 = 440.0e3;

/// Specific gravity of gasoline and cycle oils, where their heat is counted.
/// numbers: published (Pashikanti 2011, PDF page 206)
pub const GRAVITY: [f64; 2] = [0.7, 1.0];

/// What a refinery reports of a cracker's gas.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Group {
    /// Hydrogen, methane, ethane and ethylene.
    Dry,
    C3,
    /// Butanes and butenes, and the few pentenes of the gas.
    C4,
}

/// The gas of [`super::GASES`] once more, with its isomers apart, because their heats of formation differ. In 100 molecules: hydrogen, methane, ethane,
/// ethylene, propane, propylene, butane, isobutane, isobutene, cis- and trans-2-butene and pentenes.
/// numbers: published (Pashikanti 2011, PDF pages 207 and 208)
pub const MOLECULES: [(GasPart, Group); 12] = [
    (gas(0, 2, 10.770), Group::Dry),
    (gas(1, 4, 9.847), Group::Dry),
    (gas(2, 6, 4.737), Group::Dry),
    (gas(2, 4, 4.773), Group::Dry),
    (gas(3, 8, 9.415), Group::C3),
    (gas(3, 6, 28.975), Group::C3),
    (gas(4, 10, 3.318), Group::C4),
    (gas(4, 10, 12.553), Group::C4),
    (gas(4, 8, 8.769), Group::C4),
    (gas(4, 8, 2.752), Group::C4),
    (gas(4, 8, 3.922), Group::C4),
    (gas(5, 10, 0.169), Group::C4),
];

/// Kilograms of dry gas, C3 and C4 as kilomoles of [`MOLECULES`]. `grams` in a mole of each element.
pub fn molecules(kilograms: [f64; 3], grams: Elements) -> [f64; 12] {
    let weight =
        |part: &GasPart| f64::from(part.carbon) * grams[0] + f64::from(part.hydrogen) * grams[1];
    MOLECULES.map(|(part, group)| {
        let same = MOLECULES.iter().filter(|other| other.1 == group);
        let together: f64 = same.map(|(gas, _)| gas.percent * weight(gas)).sum();
        kilograms[group as usize] * part.percent / together
    })
}

/// How much air comes to the regenerator.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Air {
    /// Kilomoles, dry.
    Kilomoles(f64),
    /// As much as leaves this part of oxygen in the dry flue gas.
    Leaves(f64),
}

/// A cracker over some span of time, all but its coke. Amounts in kilograms and kilomoles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cracking<'a> {
    pub feed_kg: f64,
    /// Specific gravity.
    pub feed_gravity: f64,
    pub feed_k: f64,
    /// At the riser's end.
    pub outlet_k: f64,
    /// Of the flue gas where it leaves the regenerator.
    pub flue_k: f64,
    /// Kilomoles of each of [`MOLECULES`].
    pub gases: [f64; 12],
    pub hydrogen_sulfide: f64,
    /// Gasoline and cycle oils: kilograms and specific gravity.
    pub liquids: &'a [(f64, f64)],
    /// J that a kilogram of `liquids` holds beyond the law: [`MORE_J_KG`], or nothing.
    pub more_j_kg: f64,
    /// Kilomoles of steam to the riser and the stripper, and what one of them brings, J.
    pub steam: f64,
    pub steam_j_kmol: f64,
    pub air: Air,
    pub air_j_kmol: f64,
    /// Wt% of hydrogen in what the coke holds of carbon and hydrogen.
    pub coke_hydrogen: f64,
    /// Kilograms of sulfur and nitrogen that burn with it.
    pub coke_sulfur: f64,
    pub coke_nitrogen: f64,
    pub lost_j: f64,
}

/// numbers: exact
const STANDARD_K: f64 = 298.15;
/// Moles in a kilomole.
/// numbers: exact
const MOLES: f64 = 1000.0;

/// The records that the balance needs.
#[derive(Clone, Debug, PartialEq)]
pub struct Balance {
    /// In the order of [`MOLECULES`].
    gases: [HeatRecord; 12],
    hydrogen_sulfide: HeatRecord,
    steam: HeatRecord,
    flue: Regenerator,
    grams: Elements,
    /// J that a kilomole of an element brings to an oil by the law, in the order of [`Elements`].
    bound: Elements,
}

/// What the balance asks of the coke: J without any, and J that a kilogram of carbon and hydrogen gives.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Need {
    fixed: f64,
    burnt: f64,
}

impl Balance {
    /// `grams` in a mole of each element.
    pub fn new(data: &GasData, grams: Elements) -> Result<Self, GasError> {
        let [carbon, hydrogen, sulfur, nitrogen, oxygen, ..] = grams;
        let kilograms = [carbon, hydrogen, sulfur, nitrogen, oxygen].map(|g| g / MOLES);
        let law = bound_in_fuel(kilograms).map(|(_, joules)| joules * MOLES);
        let mut bound = [0.0; 7];
        bound[..5].copy_from_slice(&law);
        Ok(Self {
            gases: [
                data.record("H2")?,
                data.record("CH4")?,
                data.record("C2H6")?,
                data.record("C2H4")?,
                data.record("C3H8")?,
                propylene(),
                butane(),
                isobutane(),
                isobutene(),
                cis_2_butene(),
                trans_2_butene(),
                pentene(),
            ],
            hydrogen_sulfide: hydrogen_sulfide(),
            steam: data.record("H2O")?,
            flue: Regenerator::new(data)?,
            grams,
            bound,
        })
    }

    /// J that a kilomole of dry air brings, with nothing for its heat of formation because it has none.
    pub fn air_j_kmol(&self, kelvin: f64) -> Result<f64, GasError> {
        self.flue.heat(&air(1.0), kelvin)
    }

    /// The same for steam, with its heat of formation.
    pub fn steam_j_kmol(&self, kelvin: f64) -> Result<f64, GasError> {
        Ok(MOLES * at(&self.steam, kelvin)?)
    }

    /// J in the gases above the oil that they came from.
    fn gases_j(&self, cracking: &Cracking<'_>) -> Result<f64, GasError> {
        let kelvin = cracking.outlet_k;
        let [carbon, hydrogen, sulfur, ..] = self.bound;
        let sulfide = MOLES * at(&self.hydrogen_sulfide, kelvin)? - 2.0 * hydrogen - sulfur;
        let mut sum = cracking.hydrogen_sulfide * sulfide;
        for (((part, _), record), kmol) in MOLECULES.iter().zip(&self.gases).zip(cracking.gases) {
            let law = f64::from(part.carbon) * carbon + f64::from(part.hydrogen) * hydrogen;
            sum += kmol * (MOLES * at(record, kelvin)? - law);
        }
        Ok(sum)
    }

    fn need(&self, c: &Cracking<'_>) -> Result<Need, GasError> {
        let positive = [c.feed_kg, c.feed_gravity, c.feed_k, c.outlet_k, c.flue_k];
        let mut liquids = c.liquids.iter().flat_map(|&(kg, gravity)| [kg, gravity]);
        let amounts = c.gases.iter().chain([
            &c.hydrogen_sulfide,
            &c.steam,
            &c.coke_sulfur,
            &c.coke_nitrogen,
            &c.lost_j,
        ]);
        let sound = positive.iter().all(|x| x.is_finite() && *x > 0.0)
            && amounts.copied().all(|x| x.is_finite() && x >= 0.0)
            && liquids.all(|x| x.is_finite() && x >= 0.0)
            && [c.more_j_kg, c.steam_j_kmol, c.air_j_kmol]
                .iter()
                .all(|x| x.is_finite())
            && (0.0..100.0).contains(&c.coke_hydrogen);
        if !sound {
            return Err(GasError::Refused("a cracker's balance".into()));
        }
        let [carbon, hydrogen, sulfur, nitrogen, ..] = self.grams;
        let held = c.coke_hydrogen / 100.0;
        // For a kilogram of carbon and hydrogen, and for what burns beside it.
        let coke = burnt([(1.0 - held) / carbon, held / hydrogen, 0.0, 0.0]);
        let beside = burnt([0.0, 0.0, c.coke_sulfur / sulfur, c.coke_nitrogen / nitrogen]);
        let formed = |kg: [f64; 4]| -> f64 {
            let each = kg.iter().zip(&self.grams).zip(&self.bound);
            each.map(|((kg, grams), bound)| kg / grams * bound).sum()
        };
        let flue = |gas: &FlueGas| self.flue.heat(gas, c.flue_k);
        let mut burns = formed([1.0 - held, held, 0.0, 0.0]) - flue(&coke)?;
        let mut fixed = flue(&beside)? - formed([0.0, 0.0, c.coke_sulfur, c.coke_nitrogen]);
        let warmed = self.air_j_kmol(c.flue_k)? - c.air_j_kmol;
        match c.air {
            Air::Kilomoles(kmol) if kmol.is_finite() && kmol >= 0.0 => fixed += kmol * warmed,
            Air::Leaves(part) if (0.0..OXYGEN_IN_AIR).contains(&part) => {
                burns -= air_for(&coke, part) * warmed;
                fixed += air_for(&beside, part) * warmed;
            }
            _ => return Err(GasError::Refused("the air of a cracker".into())),
        }
        fixed += self.gases_j(c)? + c.lost_j;
        for &(kg, gravity) in c.liquids {
            fixed += kg * (vapor(c.outlet_k, gravity) + c.more_j_kg);
        }
        fixed += c.steam * (self.steam_j_kmol(c.outlet_k)? - c.steam_j_kmol);
        fixed -= c.feed_kg * liquid(c.feed_k, c.feed_gravity);
        if burns > 0.0 {
            Ok(Need {
                fixed,
                burnt: burns,
            })
        } else {
            // The flue gas would carry off more than the coke gives.
            Err(GasError::NoConvergence { iterations: 0 })
        }
    }

    /// Kilograms of carbon and hydrogen that the coke must hold. Less than nothing where the feed brings heat enough by itself.
    pub fn coke(&self, cracking: &Cracking<'_>) -> Result<f64, GasError> {
        let need = self.need(cracking)?;
        Ok(need.fixed / need.burnt)
    }

    /// J by which the balance is open with that many kilograms of coke: what leaves less what comes.
    pub fn open_j(&self, cracking: &Cracking<'_>, coke_kg: f64) -> Result<f64, GasError> {
        let need = self.need(cracking)?;
        Ok(need.fixed - need.burnt * coke_kg)
    }

    /// J that cracking takes: gas, vapors and coke at the riser's outlet, less the feed's vapor there.
    pub fn cracking_j(
        &self,
        c: &Cracking<'_>,
        coke_kg: f64,
        coke_j_kg_k: f64,
    ) -> Result<f64, GasError> {
        let oils = c.liquids.iter();
        let oils = oils.map(|&(kg, gravity)| kg * (vapor(c.outlet_k, gravity) + c.more_j_kg));
        let coke = coke_kg * coke_j_kg_k * (c.outlet_k - STANDARD_K);
        let feed = c.feed_kg * vapor(c.outlet_k, c.feed_gravity);
        Ok(self.gases_j(c)? + oils.sum::<f64>() + coke - feed)
    }

    /// Kilomoles of air that leave a part of oxygen, 0 to 1, in the dry flue gas of so many kilograms of coke.
    pub fn air_kmol(&self, coke: &Elements, leaves: f64) -> Result<f64, GasError> {
        if !(0.0..OXYGEN_IN_AIR).contains(&leaves) {
            return Err(GasError::OutsideDomain {
                variable: "oxygen in a cracker's dry flue gas",
                value: leaves,
                supported: [0.0, OXYGEN_IN_AIR],
            });
        }
        let kmol = std::array::from_fn(|i| coke[i] / self.grams[i]);
        Ok(air_for(&burnt(kmol), leaves))
    }
}

fn at(record: &HeatRecord, kelvin: f64) -> Result<f64, GasError> {
    record
        .enthalpy(kelvin)
        .map_err(|_| GasError::OutsideDomain {
            variable: "temperature of a cracker's gas, K",
            value: kelvin,
            supported: record.range_k(),
        })
}

/// Kilomoles of dry air as a gas.
fn air(kmol: f64) -> FlueGas {
    FlueGas {
        oxygen: OXYGEN_IN_AIR * kmol,
        nitrogen: (1.0 - OXYGEN_IN_AIR) * kmol,
        ..burnt([0.0; 4])
    }
}

/// What kilomoles of carbon, hydrogen, sulfur and nitrogen burn to. Its oxygen is less than nothing: that much is taken from the air.
fn burnt([carbon, hydrogen, sulfur, nitrogen]: [f64; 4]) -> FlueGas {
    FlueGas {
        carbon_dioxide: carbon,
        carbon_monoxide: 0.0,
        oxygen: -(carbon + hydrogen / 4.0 + sulfur), // numbers: exact
        sulfur_dioxide: sulfur,
        nitrogen: nitrogen / 2.0,
        water: hydrogen / 2.0,
    }
}

/// Kilomoles of air that must come so that `leaves` of the dry gas is oxygen.
fn air_for(gas: &FlueGas, leaves: f64) -> f64 {
    // The gas counts its oxygen as taken, so what it says of its dry part holds for any amount of air.
    (leaves * gas.dry() - gas.oxygen) / (OXYGEN_IN_AIR - leaves)
}

/// J/kg of an oil as a liquid, above a liquid at 25 °C, by the National Bureau of Standards.
fn liquid(kelvin: f64, gravity: f64) -> f64 {
    cuts::heat(kelvin, gravity).liquid - cuts::heat(STANDARD_K, gravity).liquid
}

/// The same for its vapor. The Bureau measured up to 750 °F. The plant's riser ends at about 1,020 °F.
fn vapor(kelvin: f64, gravity: f64) -> f64 {
    cuts::heat(kelvin, gravity).vapor - cuts::heat(STANDARD_K, gravity).liquid
}
