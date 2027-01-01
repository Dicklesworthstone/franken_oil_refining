//! Between the network's books and the equation of state (RC-33.46, RC-33.47).
//!
//! The network counts components, and the equation of state counts substances. [`Oils`] says which substances stand for a component, and in what shares.
//! Those shares hold anew in each unit: what a drum changes between two isomers is lost behind it.
//!
//! **Heat.** The network prices a component by its own record, with its heat of formation, and the equation knows only the way from the ideal gas at 25 °C.
//! So [`Books`] give a stream the record's heat as a vapor at one temperature, the datum, and from there on the equation's. A drum and a reactor then speak
//! of the same heats of formation, and a datum between the limits of all records serves streams that are colder than any of them.
//!
//! **Oils (RC-33.68).** Of an oil the network knows only the elements. [`Oils::with_oils`] lets the cuts of its boiling curve stand for it. A unit may part
//! them, and each stream then gets the oil's elements by weight: what the cuts differ in is lost between two units. At the datum an oil is a liquid.

use crate::coker::kernel::grams;
use crate::staged::{ColumnError, dot};
use forl_unitops::network::caloric::{CaloricPackage, CaloricPhase};
use forl_unitops::network::hydrocarbons::{Hydrocarbons, PHASES_PA, RANGE_K, RANGE_PA, Side};
use forl_unitops::network::limits::{LimitUse, Origin};
use forl_unitops::network::petroleum::Cut;
use forl_unitops::network::published::ModelError;
use forl_unitops::network::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, Encoder, EnergyCard,
    EnergyReferenceMismatch, FlowEnthalpyPort, FormationEnthalpy, MaterialAmount, ProcessStream,
    ResidualEnthalpy, SensibleEnthalpy, StreamInventory, TotalEnthalpy, bind_card,
};
use std::ops::Range;

/// Micromoles in a mole.
pub(crate) const UMOL: f64 = 1e6; // numbers: exact

/// Where a liquid oil's heat hands over from the network's record to the equation, beside the datum's temperature. A liquid hardly feels it.
/// numbers: exact
const DATUM_PA: f64 = 1e5;
/// Where the temperature of a gas from a header is sought, K. The gas records begin at the first.
/// numbers: solver
const HEADER_K: [f64; 2] = [300.0, 600.0];

/// An oil of the network: its component, its cuts, and each cut's part of its weight.
pub type Oil = (ComponentIx, Vec<Cut>, Vec<f64>);

/// The substances that stand for the network's components.
#[derive(Clone, Debug)]
pub struct Oils {
    substances: Hydrocarbons,
    /// Which of the substances stand for each component.
    of: Vec<(ComponentIx, Range<usize>)>,
    /// Each substance's share among the molecules of its component.
    shares: Vec<f64>,
    /// From here on the substances are cuts of oils.
    cuts_from: usize,
    /// Grams in a mole of each element that an oil holds. All zero where no oil is known.
    grams: [f64; 7],
}

impl Oils {
    /// Each component with its substances and their shares, on any scale. A substance must have the component's formula.
    pub fn new(
        layout: &ComponentLayout,
        parts: &[(ComponentIx, Vec<(&str, f64)>)],
    ) -> Result<Self, ModelError> {
        let names: Vec<&str> = parts.iter().flat_map(|p| p.1.iter().map(|s| s.0)).collect();
        Self::standing(layout, parts, Hydrocarbons::new(&names)?)
    }

    fn standing(
        layout: &ComponentLayout,
        parts: &[(ComponentIx, Vec<(&str, f64)>)],
        substances: Hydrocarbons,
    ) -> Result<Self, ModelError> {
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
            cuts_from: shares.len(),
            substances,
            of,
            shares,
            grams: [0.0; 7],
        })
    }

    /// The same with gases and olefins among the substances, and with oils behind them.
    pub fn with_oils(
        layout: &ComponentLayout,
        weights: &AtomicWeights,
        parts: &[(ComponentIx, Vec<(&str, f64)>)],
        oils: &[Oil],
    ) -> Result<Self, ModelError> {
        let names: Vec<&str> = parts.iter().flat_map(|p| p.1.iter().map(|s| s.0)).collect();
        let cuts: Vec<Cut> = oils.iter().flat_map(|oil| oil.1.clone()).collect();
        let mut all = Self::standing(layout, parts, Hydrocarbons::with_cuts(&names, &cuts)?)?;
        for (component, cuts, mass) in oils {
            let here = all.shares.len()..all.shares.len() + cuts.len();
            let positive = mass.iter().all(|part| part.is_finite() && *part > 0.0);
            let known = all.of.iter().any(|known| known.0 == *component);
            if cuts.is_empty() || cuts.len() != mass.len() || !positive || known {
                return Err(ModelError::InvalidOperation);
            }
            let slot = layout.slots().iter().find(|slot| slot.0 == *component);
            if !matches!(slot, Some((_, ComponentKind::Pseudocomponent { .. }))) {
                return Err(ModelError::UncharacterizedComponent(*component));
            }
            let moles: Vec<f64> = mass.iter().zip(cuts).map(|(m, c)| m / c.kg_mol).collect();
            let sum: f64 = moles.iter().sum();
            all.shares.extend(moles.iter().map(|n| n / sum));
            all.of.push((*component, here));
        }
        all.grams = grams(weights)?;
        Ok(all)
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
                    Some((_, here)),
                    MaterialAmount::Attributed {
                        bulk_umol,
                        ash_ug: 0,
                    },
                ) => {
                    let grams = bulk_umol.iter().zip(self.grams).map(|(n, g)| *n as f64 * g);
                    let kg = grams.sum::<f64>() / UMOL / 1e3; // numbers: exact
                    let kg_mol = &self.substances.kg_mol()[here.clone()];
                    let mol = kg / dot(&self.shares[here.clone()], kg_mol);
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

    pub(crate) fn datum_k(&self) -> f64 {
        self.datum_k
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
        let (oils, weights) = (&self.oils, self.weights);
        let substances = &oils.substances;
        let is_oil = |ix| {
            let mut found = oils.of.iter().filter(|known| known.0 == ix);
            found.any(|(_, here)| here.start >= oils.cuts_from)
        };
        // The records do not ask for the pressure, as long as it lies within their limits.
        let phase = |ix: Option<ComponentIx>| match ix {
            Some(ix) if is_oil(ix) => CaloricPhase::Liquid,
            _ => CaloricPhase::Vapor,
        };
        let caloric = self.caloric;
        let found =
            caloric.evaluate_mixed(layout, inventory, weights, self.datum_k, DATUM_PA, phase)?;
        let mut gases = moles.to_vec();
        gases[oils.cuts_from..].fill(0.0);
        let all: f64 = gases.iter().sum();
        let mut ideal = if all > 0.0 {
            all * substances.ideal_j_mol(self.datum_k, &gases)?
        } else {
            0.0
        };
        // An oil's weight decides, not which of its cuts are here: so the heats of parted streams add up.
        for (_, here) in oils.of.iter().filter(|(_, r)| r.start >= oils.cuts_from) {
            let kg_mol = &substances.kg_mol()[here.clone()];
            let kg = dot(&moles[here.clone()], kg_mol);
            if kg > 0.0 {
                let shares = &oils.shares[here.clone()];
                let mut whole = vec![0.0; moles.len()];
                whole[here.clone()].copy_from_slice(shares);
                let liquid = substances.phase(self.datum_k, DATUM_PA, &whole, Side::Liquid)?;
                ideal += kg * liquid.j_mol / dot(shares, kg_mol);
            }
        }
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

    /// The heat of gases by the network's records alone, J. `moles` come in the order of the substances.
    pub(crate) fn record_j(
        &self,
        layout: &ComponentLayout,
        moles: &[f64],
        kelvin: f64,
    ) -> Result<f64, ModelError> {
        let rows = self.oils.of.iter().map(|(ix, here)| {
            let mol: f64 = moles[here.clone()].iter().sum();
            let umol = (mol * UMOL).round_ties_even() as i64;
            let carry_nmol = 0;
            (*ix, MaterialAmount::Species { umol, carry_nmol })
        });
        let gas = StreamInventory::new(layout, rows.collect::<Vec<_>>(), [])?;
        let vapor = |_: Option<ComponentIx>| CaloricPhase::Vapor;
        let (caloric, weights) = (self.caloric, self.weights);
        let found = caloric.evaluate_mixed(layout, &gas, weights, kelvin, DATUM_PA, vapor)?;
        Ok(found.unrounded_j)
    }

    /// A gas from a header after so many micromoles of one of its components have been taken from it. The rest stays as warm.
    pub(crate) fn without(
        &self,
        layout: &ComponentLayout,
        gas: &ProcessStream,
        ix: ComponentIx,
        taken_umol: i64,
    ) -> Result<ProcessStream, ModelError> {
        let holds = match gas.inventory.rows().get(&ix) {
            Some(&MaterialAmount::Species { umol, .. }) => umol,
            _ => 0,
        };
        if taken_umol < 0 || taken_umol > holds {
            return Err(ModelError::OutsideRange {
                variable: "taken_from_the_header_umol",
                value: taken_umol as f64,
                supported: [0.0, holds as f64],
            });
        }
        let vapor = |_: Option<ComponentIx>| CaloricPhase::Vapor;
        let (caloric, weights) = (self.caloric, self.weights);
        let before = self.joules(gas)? as f64;
        let all = &gas.inventory;
        let kelvin =
            caloric.temperature(layout, all, weights, before, DATUM_PA, HEADER_K, vapor)?;
        let rows = all.rows().iter().map(|(at, amount)| match amount {
            &MaterialAmount::Species { umol, carry_nmol } if *at == ix => {
                let umol = umol - taken_umol;
                (*at, MaterialAmount::Species { umol, carry_nmol })
            }
            other => (*at, *other),
        });
        let rest = StreamInventory::new(layout, rows.collect::<Vec<_>>(), [])?;
        let found = caloric.evaluate_mixed(layout, &rest, weights, kelvin, DATUM_PA, vapor)?;
        let (reference, zero) = (caloric.reference(), 0);
        let joules = found.unrounded_j.round_ties_even() as i64;
        let enthalpy = TotalEnthalpy::compose(
            FormationEnthalpy::on_reference(reference, joules),
            SensibleEnthalpy::on_reference(reference, zero),
            ResidualEnthalpy::on_reference(reference, zero),
            reference,
        )?;
        Ok(ProcessStream {
            inventory: rest,
            enthalpy,
        })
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

/// How near the trays of a column came to where the equation of state was held against no vapor pressure, and refuses.
pub(crate) fn tested(
    kelvin: impl IntoIterator<Item = f64>,
    pascal: impl IntoIterator<Item = f64>,
) -> Vec<LimitUse> {
    inside(kelvin, pascal, RANGE_PA)
}

/// The same for a mixture at rest, as in a drum, which is calculated up to a higher pressure.
pub fn rests(kelvin: f64, pascal: f64) -> Vec<LimitUse> {
    inside([kelvin], [pascal], PHASES_PA)
}

fn inside(
    kelvin: impl IntoIterator<Item = f64>,
    pascal: impl IntoIterator<Item = f64>,
    range_pa: [f64; 2],
) -> Vec<LimitUse> {
    let origin = Origin::ModelAssumption;
    let all = [
        LimitUse::nearest(origin, "temperature", "inside (K)", kelvin, RANGE_K),
        LimitUse::nearest(origin, "pressure", "inside (Pa)", pascal, range_pa),
    ];
    all.into_iter().flatten().collect()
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
