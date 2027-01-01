//! The drum as a unit of the network (RC-33.46).
//!
//! [`Books`] stand between the network's components and heats and those of the equation of state. The gas is counted in whole micromoles and the liquid is
//! the rest, so nothing gets lost.

use super::{Drum, Parted, Stream};
use crate::oils::{Books, Oils, UMOL, refusal, rests};
use forl_unitops::network::published::ModelError;
use forl_unitops::network::{
    ComponentLayout, EnergyCard, KernelOutput, KernelSpec, MaterialAmount, ProcessHoldup,
    ProcessStream, Rung, StreamInventory, UnitKernel, check_flow_inlets, check_inputs,
};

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
    books: Books<'a>,
}

impl<'a> DrumKernel<'a> {
    pub fn new(
        source: &EnergyCard,
        inlets: usize,
        drum: Drum,
        books: Books<'a>,
    ) -> Result<Self, ModelError> {
        if inlets == 0 {
            return Err(ModelError::InvalidOperation);
        }
        // The equation refuses a state that it does not cover, and it should do so before the first stream comes.
        let substances = books.oils().substances();
        let whole = vec![1.0; substances.kg_mol().len()];
        substances.split(drum.kelvin, drum.pascal, &whole)?;
        let card = books.bind(
            source,
            "forl.flowsheet.drum-card.provisional.v1",
            &[drum.kelvin, drum.pascal],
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
        Ok(Self { spec, drum, books })
    }

    pub fn drum(&self) -> Drum {
        self.drum
    }

    pub fn oils(&self) -> &Oils {
        self.books.oils()
    }

    pub fn books(&self) -> &Books<'a> {
        &self.books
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
        let oils = self.books.oils();
        let feed_moles = oils.moles(&feed)?;
        let feed_stream = Stream {
            mol_s: feed_moles,
            w: 0.0,
        };
        let parted = self
            .drum
            .part(oils.substances(), &[&feed_stream])
            .map_err(refusal)?;

        let mut rows = [Vec::new(), Vec::new()];
        for (ix, here) in oils.of() {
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
            let stream = self
                .books
                .stream(layout, inventory, &phase.mol_s, phase.w)?;
            heat += self.books.joules(&stream)?;
            outlets.push(stream);
        }
        for stream in inputs {
            heat -= self.books.joules(stream)?;
        }
        let mut output = KernelOutput::transfer(outlets);
        output.heat_into_unit_j = i64::try_from(heat).map_err(|_| ModelError::Overflow)?;
        output.limits = rests(self.drum.kelvin, self.drum.pascal);
        Ok(DrumRun { output, parted })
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
