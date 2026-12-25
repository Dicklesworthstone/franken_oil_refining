//! Between the network's books and the equation of state (RC-33.46, RC-33.47).
//!
//! The network counts components, and the equation of state counts substances. [`Oils`] says which substances stand for a component, and in what shares.
//! Those shares hold anew in each unit: what a drum changes between two isomers is lost behind it.
//!
//! **Heat.** The network prices a component by its own record, with its heat of formation, and the equation knows only the way from the ideal gas at 25 °C.
//! So [`Books`] give a stream the record's heat as a vapor at one temperature, the datum, and from there on the equation's. A drum and a reactor then speak
//! of the same heats of formation, and a datum between the limits of all records serves streams that are colder than any of them.

use crate::staged::ColumnError;
use forl_unitops::network::caloric::{CaloricPackage, CaloricPhase};
use forl_unitops::network::hydrocarbons::Hydrocarbons;
use forl_unitops::network::published::ModelError;
use forl_unitops::network::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, Encoder, EnergyCard,
    EnergyReferenceMismatch, FlowEnthalpyPort, FormationEnthalpy, MaterialAmount, ProcessStream,
    ResidualEnthalpy, SensibleEnthalpy, StreamInventory, TotalEnthalpy, bind_card,
};
use std::ops::Range;

/// Micromoles in a mole.
pub(crate) const UMOL: f64 = 1e6; // numbers: exact

/// The substances that stand for the network's components.
#[derive(Clone, Debug)]
pub struct Oils {
    substances: Hydrocarbons,
    /// Which of the substances stand for each component.
    of: Vec<(ComponentIx, Range<usize>)>,
    /// Each substance's share among the molecules of its component.
    shares: Vec<f64>,
}

impl Oils {
    /// Each component with its substances and their shares, on any scale. A substance must have the component's formula.
    pub fn new(
        layout: &ComponentLayout,
        parts: &[(ComponentIx, Vec<(&str, f64)>)],
    ) -> Result<Self, ModelError> {
        let names: Vec<&str> = parts.iter().flat_map(|p| p.1.iter().map(|s| s.0)).collect();
        let substances = Hydrocarbons::new(&names)?;
        let formulas: Vec<_> = substances.atoms().collect();
        let mut of: Vec<(ComponentIx, Range<usize>)> = Vec::new();
        let mut shares = Vec::new();
        for (component, stand) in parts {
            let all: f64 = stand.iter().map(|s| s.1).sum();
            let positive = stand.iter().all(|s| s.1.is_finite() && s.1 > 0.0);
            if stand.is_empty() || !positive || of.iter().any(|known| known.0 == *component) {
                return Err(ModelError::InvalidOperation);
            }
            let here = shares.len()..shares.len() + stand.len();
            let slot = layout.slots().iter().find(|slot| slot.0 == *component);
            let Some((_, ComponentKind::DefinedSpecies { atoms, .. })) = slot else {
                return Err(ModelError::UncharacterizedComponent(*component));
            };
            // The layout names elements by their number, the lightest first. A cut of an oil has no formula.
            let formula = |held: Option<[u16; 5]>| {
                held.is_some_and(|[c, h, s, n, o]| {
                    let each = [(1, h), (6, c), (7, n), (8, o), (16, s)];
                    let held = each.into_iter().filter(|atom| atom.1 > 0);
                    held.eq(atoms.iter().copied())
                })
            };
            if !here.clone().all(|i| formula(formulas[i])) {
                return Err(ModelError::WrongFormula(*component));
            }
            shares.extend(stand.iter().map(|s| s.1 / all));
            of.push((*component, here));
        }
        Ok(Self {
            substances,
            of,
            shares,
        })
    }

    pub fn substances(&self) -> &Hydrocarbons {
        &self.substances
    }

    /// Which of the substances stand for each component.
    pub(crate) fn of(&self) -> &[(ComponentIx, Range<usize>)] {
        &self.of
    }

    /// Moles of each substance in amounts that hold nothing else.
    pub fn moles(&self, inventory: &StreamInventory) -> Result<Vec<f64>, ModelError> {
        if inventory.traces().values().any(|&amount| amount != 0) {
            return Err(ModelError::TraceInventory);
        }
        let mut moles = vec![0.0; self.shares.len()];
        for (&ix, amount) in inventory.rows() {
            match (self.of.iter().find(|known| known.0 == ix), amount) {
                (Some((_, here)), &MaterialAmount::Species { umol, carry_nmol }) => {
                    let mol = (umol as f64 + f64::from(carry_nmol) / 1e3) / UMOL; // numbers: exact
                    for i in here.clone() {
                        moles[i] = mol * self.shares[i];
                    }
                }
                (
                    None,
                    MaterialAmount::Species {
                        umol: 0,
                        carry_nmol: 0,
                    },
                ) => {}
                _ => return Err(ModelError::UncharacterizedComponent(ix)),
            }
        }
        Ok(moles)
    }
}

/// The substances, and what a stream of them costs on the network's scale.
#[derive(Clone)]
pub struct Books<'a> {
    oils: Oils,
    datum_k: f64,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
}

impl<'a> Books<'a> {
    /// `datum_k` is where the network's records hand over to the equation of state. All of them must know a vapor there.
    pub fn new(
        oils: Oils,
        datum_k: f64,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
    ) -> Self {
        Self {
            oils,
            datum_k,
            weights,
            caloric,
        }
    }

    pub fn oils(&self) -> &Oils {
        &self.oils
    }

    /// A unit's card with everything in it that these books and the unit's own numbers decide.
    pub(crate) fn bind(
        &self,
        source: &EnergyCard,
        schema: &'static str,
        numbers: &[f64],
    ) -> Result<EnergyCard, ModelError> {
        if source.reference() != self.caloric.reference() {
            return Err(ModelError::Reference(EnergyReferenceMismatch {
                expected: source.reference(),
                actual: self.caloric.reference(),
            }));
        }
        let mut parameters = Encoder::new();
        parameters.field(self.weights.digest().as_bytes());
        parameters.field(&self.caloric.identity_bytes());
        for number in numbers.iter().chain([&self.datum_k]) {
            parameters.field(&number.to_bits().to_le_bytes());
        }
        let names: Vec<_> = self.oils.substances.names().collect();
        for (component, here) in &self.oils.of {
            parameters.field(&component.0.to_le_bytes());
            for i in here.clone() {
                parameters.field(names[i].as_bytes());
                parameters.field(&self.oils.shares[i].to_bits().to_le_bytes());
            }
        }
        Ok(bind_card(source, schema, &parameters.into_bytes())?)
    }

    /// What lies between the network's heat of these amounts and the equation's, J, and the first of the two.
    fn datum_j(
        &self,
        layout: &ComponentLayout,
        inventory: &StreamInventory,
        moles: &[f64],
    ) -> Result<[f64; 2], ModelError> {
        let (weights, vapor) = (self.weights, CaloricPhase::Vapor);
        // The records do not ask for the pressure, as long as it lies within their limits.
        let found = self
            .caloric
            .evaluate(layout, inventory, weights, self.datum_k, 1e5, vapor)?;
        let all: f64 = moles.iter().sum();
        let ideal = if all > 0.0 {
            all * self.oils.substances.ideal_j_mol(self.datum_k, moles)?
        } else {
            0.0
        };
        Ok([ideal, found.unrounded_j])
    }

    /// Amounts with the heat that the equation gives a phase of these moles, J above the ideal gases at 25 °C.
    pub(crate) fn stream(
        &self,
        layout: &ComponentLayout,
        inventory: StreamInventory,
        moles: &[f64],
        joules: f64,
    ) -> Result<ProcessStream, ModelError> {
        let reference = self.caloric.reference();
        let [ideal, formed] = self.datum_j(layout, &inventory, moles)?;
        let whole = |joules: f64| -> Result<i64, ModelError> {
            // Beyond 2^53 a float no longer counts joules. numbers: exact
            if joules.is_finite() && joules.abs() < 9e15 {
                Ok(joules.round_ties_even() as i64)
            } else {
                Err(ModelError::Overflow)
            }
        };
        let enthalpy = TotalEnthalpy::compose(
            FormationEnthalpy::on_reference(reference, whole(formed)?),
            SensibleEnthalpy::on_reference(reference, 0),
            ResidualEnthalpy::on_reference(reference, whole(joules - ideal)?),
            reference,
        )?;
        Ok(ProcessStream {
            inventory,
            enthalpy,
        })
    }

    /// A stream's heat on the network's scale, J.
    pub(crate) fn joules(&self, stream: &ProcessStream) -> Result<i128, ModelError> {
        let joules = stream.flow_enthalpy_on(self.caloric.reference())?;
        Ok(i128::from(joules))
    }

    /// The heat of these amounts at rest at one temperature and pressure, J on the network's scale, whatever part of them boils.
    pub fn at_rest(
        &self,
        layout: &ComponentLayout,
        inventory: &StreamInventory,
        kelvin: f64,
        pascal: f64,
    ) -> Result<f64, ModelError> {
        let moles = self.oils.moles(inventory)?;
        let [ideal, formed] = self.datum_j(layout, inventory, &moles)?;
        let split = self.oils.substances.split(kelvin, pascal, &moles)?;
        let all: f64 = moles.iter().sum();
        Ok(all * split.j_mol - ideal + formed)
    }

    /// The way back: a stream's heat on the equation's scale, J.
    pub(crate) fn heat(
        &self,
        layout: &ComponentLayout,
        stream: &ProcessStream,
        moles: &[f64],
    ) -> Result<f64, ModelError> {
        let [ideal, formed] = self.datum_j(layout, &stream.inventory, moles)?;
        Ok(self.joules(stream)? as f64 - formed + ideal)
    }
}

/// A unit's failure in the network's words.
pub(crate) fn refusal(error: ColumnError) -> ModelError {
    match error {
        ColumnError::Gas(error) => ModelError::Gas(error),
        // Nothing flows, or less than nothing.
        ColumnError::InvalidOperation => ModelError::OutsideRange {
            variable: "feed_mol",
            value: 0.0,
            supported: [f64::MIN_POSITIVE, f64::MAX],
        },
        ColumnError::NothingLeft | ColumnError::DryStage(_) | ColumnError::NotSettled => {
            ModelError::NoConvergence
        }
    }
}
