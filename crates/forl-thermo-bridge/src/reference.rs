//! What the energies of a network count from, and how a number that counts from elsewhere gets there (§55.3, BD-109).
//!
//! On a formation reference every element in its usual state at 298.15 K and 1 bar has no enthalpy, and a compound has its heat of formation. A steam
//! table counts from liquid water at its triple point instead, and other tables from a temperature of their own. Between two such zeros lies a constant for
//! each substance, and an [`EnthalpyTransform`] is that constant. A [`Heat`] carries its zero along, so a number from elsewhere is refused where it does
//! not belong, and no constant is added twice.

pub use crate::package::Datum;
use crate::package::{Source, ThermoError};
use crate::records::{HeatRecord, STANDARD_K};
use crate::tube::LiquidWater;
use crate::{
    EnthalpyReferenceId, FormationEnthalpy, ResidualEnthalpy, SensibleEnthalpy, TotalEnthalpy,
};
use forl_types::{Digest32, DigestEncoder};
use std::collections::{BTreeMap, BTreeSet};

pub const STANDARD_PA: f64 = 1e5;
/// The states in which the elements have no enthalpy.
const ELEMENTS: &str = "C graphite; H2, O2, N2 gas; S orthorhombic";
/// The largest whole number up to which binary64 knows every one, J.
const WHOLE_J: f64 = (1u64 << 53) as f64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum RefPhase {
    Gas,
    Liquid,
    Solid,
}

/// What becomes of the water that burning makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeatingValueConvention {
    /// Lower heating value: combustion water is vapor at the reference state.
    Lower,
    /// Higher heating value: combustion water is liquid at the reference state.
    Higher,
}

/// A row of the table of heats of formation.
#[derive(Clone, Debug, PartialEq)]
pub struct Formation {
    pub species: String,
    pub phase: RefPhase,
    pub kg_mol: f64,
    pub j_mol: f64,
    /// How far another source may lie from it and still count from the same elements.
    pub within_j_mol: f64,
    pub source: Source,
}

/// The one reference of a network.
#[derive(Clone, Debug, PartialEq)]
pub struct EnthalpyReference {
    rows: BTreeMap<(String, RefPhase), Formation>,
    labels: BTreeSet<String>,
    water: HeatingValueConvention,
    id: EnthalpyReferenceId,
}

/// Enthalpy in a kilogram, and from where it counts.
#[derive(Clone, Debug, PartialEq)]
pub struct Heat {
    pub datum: Datum,
    /// The transform that brought it there.
    pub transform: Option<Digest32>,
    pub j_kg: f64,
}

/// The constant between two zeros, for one substance.
#[derive(Clone, Debug, PartialEq)]
pub struct EnthalpyTransform {
    from: Datum,
    to: EnthalpyReferenceId,
    offset_j_kg: f64,
    digest: Digest32,
}

/// Where a network takes a stream's enthalpy from outside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnergyPort {
    pub reference: EnthalpyReferenceId,
    /// The transform that is registered for what comes in here, if it counts from elsewhere.
    pub transform: Option<Digest32>,
}

/// What a fuel gives off when it burns at the reference state and everything is brought back there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeatingValue {
    pub reference: EnthalpyReferenceId,
    pub convention: HeatingValueConvention,
    pub j_mol: f64,
    pub j_kg: f64,
}

/// What a unit's card says that a kilogram takes up on the way from one state to another. States are numbers that the caller gives out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeatCard {
    pub from: usize,
    pub to: usize,
    pub takes_j_kg: f64,
}

impl EnthalpyReference {
    /// `labels` are the names by which sources call this same reference. Whoever declares one answers for it, and [`Self::record`] checks it.
    pub fn new(
        rows: Vec<Formation>,
        labels: BTreeSet<String>,
        water: HeatingValueConvention,
    ) -> Result<Self, ThermoError> {
        let mut known = BTreeMap::new();
        for row in rows {
            let sound = row.kg_mol.is_finite() && row.kg_mol > 0.0 && row.j_mol.is_finite();
            if !sound || !(row.within_j_mol.is_finite() && row.within_j_mol >= 0.0) {
                return Err(ThermoError::Malformed("a heat of formation"));
            }
            if known
                .insert((row.species.clone(), row.phase), row)
                .is_some()
            {
                return Err(ThermoError::Malformed("a heat of formation stands twice"));
            }
        }
        let mut body = DigestEncoder::new("forl.thermo.enthalpy-reference.provisional.v1");
        body.field(ELEMENTS.as_bytes());
        body.field(&[water as u8]);
        body.field(&(known.len() as u64).to_le_bytes());
        for row in known.values() {
            body.field(row.species.as_bytes());
            body.field(&[row.phase as u8]);
            row.source.encode(&mut body);
            for x in [row.kg_mol, row.j_mol, row.within_j_mol] {
                body.field(&x.to_bits().to_le_bytes());
            }
        }
        for x in [STANDARD_K, STANDARD_PA] {
            body.field(&x.to_bits().to_le_bytes());
        }
        for label in &labels {
            body.field(label.as_bytes());
        }
        Ok(Self {
            rows: known,
            labels,
            water,
            id: EnthalpyReferenceId(body.digest()),
        })
    }

    pub fn id(&self) -> EnthalpyReferenceId {
        self.id
    }

    pub fn formation(&self, species: &str, phase: RefPhase) -> Result<&Formation, ThermoError> {
        let row = self.rows.get(&(species.to_owned(), phase));
        row.ok_or(ThermoError::Malformed(
            "the reference has no heat of formation for this",
        ))
    }

    /// The transform of the steam tables (IAPWS-IF97). The liquid's enthalpy at the reference state comes from FrankenSim's equations and is nowhere
    /// typed in.
    pub fn steam_tables(&self) -> Result<EnthalpyTransform, ThermoError> {
        let water = self.formation("H2O", RefPhase::Liquid)?;
        let there = LiquidWater::at(STANDARD_K, STANDARD_PA);
        let there = there.map_err(|error| ThermoError::Kernel(error.to_string()))?;
        Ok(EnthalpyTransform::between(
            Datum::If97,
            there.j_kg,
            self.id,
            water.j_mol / water.kg_mol,
        ))
    }

    /// A substance's record of heat on this reference. One that counts from a temperature of its own is raised by its heat of formation. One that says it
    /// counts from the elements already is not believed, but compared with the table. A label that nobody declared is refused.
    pub fn record(
        &self,
        species: &str,
        phase: RefPhase,
        record: HeatRecord,
        datum: &Datum,
    ) -> Result<HeatRecord, ThermoError> {
        let row = self.formation(species, phase)?;
        let foreign = || ThermoError::ForeignDatum {
            slot: None,
            datum: datum.clone(),
            expected: self.id,
        };
        let near = |j_mol: f64| j_mol.abs() <= row.within_j_mol;
        match datum {
            Datum::SensibleOnly { zero_k } => {
                // Its zero lies where it says, as far as the record can be read there.
                if record.enthalpy(*zero_k).is_ok_and(|j_mol| !near(j_mol)) {
                    return Err(foreign());
                }
                Ok(record.raised(row.j_mol - record.formation()))
            }
            Datum::Named(label) if self.labels.contains(label) => {
                near(record.formation() - row.j_mol)
                    .then_some(record)
                    .ok_or_else(foreign)
            }
            Datum::Formation(id) if *id == self.id => near(record.formation() - row.j_mol)
                .then_some(record)
                .ok_or_else(foreign),
            _ => Err(foreign()),
        }
    }

    /// What a reaction at the reference state takes up, J: the heats of formation, each times what becomes more or less of its substance.
    pub fn reaction_j(&self, changes: &[(&str, RefPhase, f64)]) -> Result<f64, ThermoError> {
        let each = changes.iter().map(|&(species, phase, mol)| {
            let row = self.formation(species, phase)?;
            Ok(mol * row.j_mol)
        });
        each.sum()
    }

    /// Of a mole of fuel that takes up oxygen and leaves `dry` and this much water.
    pub fn heating_value(
        &self,
        fuel: (&str, RefPhase),
        dry: &[(&str, RefPhase, f64)],
        water_mol: f64,
    ) -> Result<HeatingValue, ThermoError> {
        let phase = match self.water {
            HeatingValueConvention::Lower => RefPhase::Gas,
            HeatingValueConvention::Higher => RefPhase::Liquid,
        };
        let burns = [(fuel.0, fuel.1, -1.0), ("H2O", phase, water_mol)];
        let j_mol = -self.reaction_j(&[&burns, dry].concat())?;
        Ok(HeatingValue {
            reference: self.id,
            convention: self.water,
            j_mol,
            j_kg: j_mol / self.formation(fuel.0, fuel.1)?.kg_mol,
        })
    }
}

impl HeatingValue {
    /// How much more a mole gives off than one of another fuel. A higher and a lower value have different references and are not compared.
    pub fn more_than(&self, other: &Self) -> Result<f64, ThermoError> {
        if self.reference == other.reference {
            Ok(self.j_mol - other.j_mol)
        } else {
            Err(ThermoError::ForeignDatum {
                slot: None,
                datum: Datum::Formation(other.reference),
                expected: self.reference,
            })
        }
    }
}

impl Heat {
    /// As [`crate::water`] and [`crate::tube`] give it.
    pub fn of_steam_tables(j_kg: f64) -> Self {
        Self {
            datum: Datum::If97,
            transform: None,
            j_kg,
        }
    }
}

impl EnthalpyTransform {
    /// From one state whose enthalpy is known on both sides, J/kg.
    pub fn between(from: Datum, there_j_kg: f64, to: EnthalpyReferenceId, here_j_kg: f64) -> Self {
        let offset_j_kg = here_j_kg - there_j_kg;
        let mut body = DigestEncoder::new("forl.thermo.enthalpy-transform.provisional.v1");
        body.field(format!("{from:?}").as_bytes());
        body.field(to.0.as_bytes());
        body.field(&offset_j_kg.to_bits().to_le_bytes());
        Self {
            from,
            to,
            offset_j_kg,
            digest: body.digest(),
        }
    }

    pub fn digest(&self) -> Digest32 {
        self.digest
    }

    pub fn offset_j_kg(&self) -> f64 {
        self.offset_j_kg
    }

    /// The same enthalpy on the other side. One that does not count from where this transform begins is refused, and so is one that has been through it.
    pub fn apply(&self, heat: &Heat) -> Result<Heat, ThermoError> {
        if heat.datum != self.from {
            return Err(ThermoError::ForeignDatum {
                slot: None,
                datum: heat.datum.clone(),
                expected: self.to,
            });
        }
        Ok(Heat {
            datum: Datum::Formation(self.to),
            transform: Some(self.digest),
            j_kg: self.offset_j_kg + heat.j_kg,
        })
    }
}

impl EnergyPort {
    /// The enthalpy of so many kilograms in whole joules. It must count from the port's reference, and have come there by the registered transform.
    pub fn takes(&self, kilograms: f64, heat: &Heat) -> Result<TotalEnthalpy, ThermoError> {
        if heat.datum != Datum::Formation(self.reference) || heat.transform != self.transform {
            return Err(ThermoError::ForeignDatum {
                slot: None,
                datum: heat.datum.clone(),
                expected: self.reference,
            });
        }
        let joules = (kilograms * heat.j_kg).round();
        if joules.is_nan() || joules.abs() > WHOLE_J {
            return Err(ThermoError::Malformed("an enthalpy beyond whole joules"));
        }
        let nothing = 0;
        TotalEnthalpy::compose(
            FormationEnthalpy::on_reference(self.reference, joules as i64),
            SensibleEnthalpy::on_reference(self.reference, nothing),
            ResidualEnthalpy::on_reference(self.reference, nothing),
            self.reference,
        )
        .map_err(|error| ThermoError::Kernel(format!("{error:?}")))
    }
}

/// A round trip through the cards that gives off heat and takes up none: the places of its cards in the list, in the order of the trip, and what a kilogram
/// gives off on it, J/kg. Each card may be wrong by `within_j_kg`.
///
/// Every card alone may look right. A boiler's that takes a tenth too little and a condenser's that gives a tenth too much are both within 15 %, and
/// steam that runs between them heats the works for nothing.
pub fn gains(cards: &[HeatCard], within_j_kg: f64) -> Option<(Vec<usize>, f64)> {
    let states = cards.iter().map(|card| card.from.max(card.to) + 1).max()?;
    // Bellman and Ford's search for a loop of negative length.
    let mut least = vec![0.0; states];
    let mut by = vec![None; states];
    let mut last = None;
    for _ in 0..=states {
        last = None;
        for (i, card) in cards.iter().enumerate() {
            let takes = least[card.from] + card.takes_j_kg + within_j_kg;
            if takes < least[card.to] {
                least[card.to] = takes;
                by[card.to] = Some(i);
                last = Some(card.to);
            }
        }
        last?;
    }
    // From here back there are more steps than states, so the way ends in the loop.
    let back = |state: usize| by[state].map(|i: usize| (i, cards[i].from));
    let mut state = last?;
    for _ in 0..states {
        state = back(state)?.1;
    }
    let (mut trip, start) = (vec![], state);
    for _ in 0..states {
        let (card, before) = back(state)?;
        trip.push(card);
        state = before;
        if state == start {
            break;
        }
    }
    trip.reverse();
    let gives = -trip.iter().map(|&i| cards[i].takes_j_kg).sum::<f64>();
    Some((trip, gives))
}
