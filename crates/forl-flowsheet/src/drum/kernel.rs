//! The drum as a unit of the network (RC-33.46).
//!
//! The network counts components, and the equation of state counts substances. [`Oils`] says which substances stand for a component, and in what shares.
//! Those shares hold anew in each unit: what a drum changes between two isomers is lost behind it.
//!
//! **Amounts.** The gas is counted in whole micromoles and the liquid is the rest, so nothing gets lost.
//!
//! **Heat.** The network prices a component by its own record, with its heat of formation, and the equation knows only the way from the ideal gas at 25 °C.
//! So a stream gets the record's heat as a vapor at one temperature, the datum, and from there on the equation's. A drum and a reactor then speak of the
//! same heats of formation, and a datum between the limits of all records serves streams that are colder than any of them.

use super::{Drum, Parted, Stream};
use crate::light_column::ColumnError;
use forl_unitops::network::caloric::{CaloricPackage, CaloricPhase};
use forl_unitops::network::hydrocarbons::Hydrocarbons;
use forl_unitops::network::published::ModelError;
use forl_unitops::network::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, Encoder, EnergyCard,
    EnergyReferenceMismatch, FlowEnthalpyPort, FormationEnthalpy, KernelOutput, KernelSpec,
    MaterialAmount, ProcessHoldup, ProcessStream, ResidualEnthalpy, Rung, SensibleEnthalpy,
    StreamInventory, TotalEnthalpy, UnitKernel, bind_card, check_flow_inlets, check_inputs,
};
use std::ops::Range;

/// Micromoles in a mole.
const UMOL: f64 = 1e6; // numbers: exact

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
            let formula = |[carbon, hydrogen]: [u16; 2]| {
                let both = [(1, hydrogen), (6, carbon)];
                let held = both.into_iter().filter(|atom| atom.1 > 0);
                held.eq(atoms.iter().copied())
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

/// What the kernel's run adds to the ledger's output.
#[derive(Debug)]
pub struct DrumRun {
    /// The liquid, then the gas.
    pub output: KernelOutput,
    /// Moles and joules of the interval, where [`Stream`] speaks of a second.
    pub parted: Parted,
}

/// Streams that meet at one temperature and pressure, come to rest and part. The liquid leaves by the first outlet and the gas by the second. The unit's heat
/// is heat and work together, of coolers as well as of compressors on the way.
pub struct DrumKernel<'a> {
    spec: KernelSpec,
    drum: Drum,
    oils: Oils,
    datum_k: f64,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
}

impl<'a> DrumKernel<'a> {
    /// `datum_k` is where the network's records hand over to the equation of state. All of them must know a vapor there.
    pub fn new(
        source: EnergyCard,
        inlets: usize,
        drum: Drum,
        oils: Oils,
        datum_k: f64,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
    ) -> Result<Self, ModelError> {
        if source.reference() != caloric.reference() {
            return Err(ModelError::Reference(EnergyReferenceMismatch {
                expected: source.reference(),
                actual: caloric.reference(),
            }));
        }
        if inlets == 0 {
            return Err(ModelError::InvalidOperation);
        }
        // The equation refuses a state that it does not cover, and it should do so before the first stream comes.
        let whole = vec![1.0; oils.shares.len()];
        oils.substances.split(drum.kelvin, drum.pascal, &whole)?;
        let mut parameters = Encoder::new();
        parameters.field(weights.digest().as_bytes());
        parameters.field(&caloric.identity_bytes());
        for number in [drum.kelvin, drum.pascal, datum_k] {
            parameters.field(&number.to_bits().to_le_bytes());
        }
        let names: Vec<_> = oils.substances.names().collect();
        for (component, here) in &oils.of {
            parameters.field(&component.0.to_le_bytes());
            for i in here.clone() {
                parameters.field(names[i].as_bytes());
                parameters.field(&oils.shares[i].to_bits().to_le_bytes());
            }
        }
        let card = bind_card(
            &source,
            "forl.flowsheet.drum-card.provisional.v1",
            &parameters.into_bytes(),
        )?;
        let spec = KernelSpec {
            card,
            rung: Rung::L1,
            inlet_count: inlets,
            outlet_count: 2,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate()?;
        Ok(Self {
            spec,
            drum,
            oils,
            datum_k,
            weights,
            caloric,
        })
    }

    pub fn drum(&self) -> Drum {
        self.drum
    }

    pub fn oils(&self) -> &Oils {
        &self.oils
    }

    /// Amounts with the heat of a phase that holds them.
    fn stream(
        &self,
        layout: &ComponentLayout,
        inventory: StreamInventory,
        phase: &Stream,
    ) -> Result<ProcessStream, ModelError> {
        let reference = self.caloric.reference();
        let vapor = CaloricPhase::Vapor;
        let (datum_k, pascal) = (self.datum_k, self.drum.pascal);
        let found =
            self.caloric
                .evaluate(layout, &inventory, self.weights, datum_k, pascal, vapor)?;
        let moles: f64 = phase.mol_s.iter().sum();
        let ideal = if moles > 0.0 {
            moles * self.oils.substances.ideal_j_mol(datum_k, &phase.mol_s)?
        } else {
            0.0
        };
        let whole = |joules: f64| -> Result<i64, ModelError> {
            // Beyond 2^53 a float no longer counts joules. numbers: exact
            if joules.is_finite() && joules.abs() < 9e15 {
                Ok(joules.round_ties_even() as i64)
            } else {
                Err(ModelError::Overflow)
            }
        };
        let enthalpy = TotalEnthalpy::compose(
            FormationEnthalpy::on_reference(reference, whole(found.unrounded_j)?),
            SensibleEnthalpy::on_reference(reference, 0),
            ResidualEnthalpy::on_reference(reference, whole(phase.w - ideal)?),
            reference,
        )?;
        Ok(ProcessStream {
            inventory,
            enthalpy,
        })
    }

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<DrumRun, ModelError> {
        check_inputs(&self.spec, layout, inputs, opening_holdup)?;
        let reference = self.spec.card.reference();
        check_flow_inlets(layout, inputs, reference)?;
        let all: Vec<_> = inputs.iter().map(|s| s.inventory.clone()).collect();
        let feed = StreamInventory::mix(layout, &all)?;
        let feed_moles = self.oils.moles(&feed)?;
        let feed_stream = Stream {
            mol_s: feed_moles,
            w: 0.0,
        };
        let parted = self
            .drum
            .part(&self.oils.substances, &[&feed_stream])
            .map_err(refusal)?;

        let mut rows = [Vec::new(), Vec::new()];
        for (ix, here) in &self.oils.of {
            let Some(&MaterialAmount::Species { umol, carry_nmol }) = feed.rows().get(ix) else {
                continue;
            };
            let gas: f64 = parted.gas.mol_s[here.clone()].iter().sum();
            let gas = ((gas * UMOL).round_ties_even() as i64).clamp(0, umol.max(0));
            // What is left below a micromole goes with the larger part. A part that is empty could not carry less than nothing.
            let larger = usize::from(gas > umol - gas);
            for (row, umol) in [(0, umol - gas), (1, gas)] {
                let carry_nmol = if row == larger { carry_nmol } else { 0 };
                rows[row].push((*ix, MaterialAmount::Species { umol, carry_nmol }));
            }
        }
        let [liquid, gas] = rows;
        let mut outlets = Vec::with_capacity(2);
        let mut heat = 0_i128;
        for (rows, phase) in [(liquid, &parted.liquid), (gas, &parted.gas)] {
            let inventory = StreamInventory::new(layout, rows, [])?;
            let stream = self.stream(layout, inventory, phase)?;
            heat += i128::from(stream.flow_enthalpy_on(reference)?);
            outlets.push(stream);
        }
        for stream in inputs {
            heat -= i128::from(stream.flow_enthalpy_on(reference)?);
        }
        let mut output = KernelOutput::transfer(outlets);
        output.heat_into_unit_j = i64::try_from(heat).map_err(|_| ModelError::Overflow)?;
        Ok(DrumRun { output, parted })
    }
}

fn refusal(error: ColumnError) -> ModelError {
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

impl UnitKernel for DrumKernel<'_> {
    type Error = ModelError;

    fn spec(&self) -> &KernelSpec {
        &self.spec
    }

    fn evaluate(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<KernelOutput, Self::Error> {
        self.evaluate_with_report(layout, inputs, opening_holdup)
            .map(|run| run.output)
    }
}
