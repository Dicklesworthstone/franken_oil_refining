//! The hydrotreater before a reformer, as a unit of the network (RC-33.72).
//!
//! ```text
//! naphtha ─► exchanger ─► charge heater ─► bed ─► exchanger ─► cooler ─► drum ─► exchanger ─► stripper ─► treated naphtha
//!    ▲                                                                    │                     │ ▲
//!    └────────────────────────── hydrogen goes round ◄────────────────────┘             vapor ◄─┘ └─ fired reboiler
//! ```
//!
//! - **The bed changes nothing.** The naphtha that comes here holds neither sulfur nor olefins. What the unit is for, it cannot show. What it costs in
//!   heat, it can: the warming of the bed, if there is any, is given and not calculated.
//! - **Hydrogen** goes round with whatever naphtha boils off in the drum. What dissolves leaves with the liquid, and the header makes it good. So no gas
//!   has to be let go.
//! - **Heat** is the equation of state's, for whatever boils at each temperature. Above the equation's last temperature the network's gas records go on.
//! - **The stripper** keeps one pressure from top to bottom. Its overhead condenses as far as the reflux asks for, and the rest leaves as vapor.
//! - The treated naphtha leaves as warm as the naphtha came. Coolers do that, and the unit's heat counts them.
//!
//! Not in here: the compressor's work, a loss of pressure between the bed and the drum, sulfur, and the catalyst.

use crate::heaters::{Exchanged, HeaterError, exchange_boiling};
use crate::light_column::{Condenser, Efficiency, Load, Settled, Trays, run};
use crate::oils::{Books, UMOL, refusal, tested};
use crate::staged::dot;
use forl_unitops::network::hydrocarbons::{Hydrocarbons, RANGE_K, Side};
use forl_unitops::network::limits::{LimitUse, Origin};
use forl_unitops::network::published::ModelError;
use forl_unitops::network::{
    ComponentIx, ComponentLayout, EnergyCard, KernelOutput, KernelSpec, MaterialAmount,
    ProcessHoldup, ProcessStream, Rung, StreamInventory, UnitKernel, check_flow_inlets,
    check_inputs,
};

/// The drum has settled when what dissolves changes by no more than this part of itself.
/// numbers: solver
const SETTLED: f64 = 1e-13;
/// numbers: solver
const TURNS: usize = 200;

/// What the unit is asked for. Temperatures in K, pressures in Pa.
#[derive(Clone, Debug, PartialEq)]
pub struct Duty {
    /// The feed before its exchanger. The drum is as cold.
    pub feed_k: f64,
    /// The feed behind it, where the charge heater begins.
    pub warmed_k: f64,
    /// The bed's inlet and outlet.
    pub inlet_k: f64,
    pub outlet_k: f64,
    /// From the exchanger to the drum.
    pub bed_pa: f64,
    /// Moles of hydrogen that go round for each kilogram of naphtha.
    pub hydrogen_mol_kg: f64,
    pub trays: Trays,
    /// The part of the way to equilibrium that a tray of the stripper goes.
    pub efficiency: f64,
    /// The stripper's feed on its tray.
    pub stripped_k: f64,
    /// Reflux and vapor of the stripper, kilograms for each kilogram of its feed.
    pub reflux: f64,
    pub vapor: f64,
    /// Under this pressure the naphtha comes, and the treated naphtha leaves.
    pub came_pa: f64,
}

impl Duty {
    fn sound(&self) -> bool {
        let numbers = [
            self.feed_k,
            self.bed_pa,
            self.hydrogen_mol_kg,
            self.efficiency,
            self.stripped_k,
            self.reflux,
            self.vapor,
            self.came_pa,
        ];
        numbers.iter().all(|x| x.is_finite() && *x > 0.0)
            && self.trays.sound()
            && self.feed_k < self.warmed_k
            && self.warmed_k <= self.inlet_k
            && self.inlet_k <= self.outlet_k
            && self.warmed_k < self.outlet_k
            && self.outlet_k.is_finite()
            && self.feed_k < self.stripped_k
            && self.vapor < 1.0 // numbers: exact
    }
}

/// What the kernel's run adds to the ledger's output. Moles and joules of the interval, where [`Settled`] speaks of a second.
#[derive(Debug)]
pub struct TreaterRun {
    /// Treated naphtha, the stripper's vapor, and what is left of the hydrogen that came.
    pub output: KernelOutput,
    /// The substances, in the order of everything below.
    pub names: Vec<String>,
    /// What goes round from the drum to the feed.
    pub round_mol: Vec<f64>,
    /// All that goes through the charge heater.
    pub charge_mol: Vec<f64>,
    /// Hydrogen that dissolves in the drum.
    pub dissolved_mol: f64,
    /// Between the bed's outlet and its feed.
    pub exchanged: Exchanged,
    /// The part of the feed's molecules that has boiled where the charge heater begins.
    pub boiled: f64,
    pub charge_j: f64,
    /// What the cooler before the drum takes.
    pub cooled_j: f64,
    /// Between the stripper's bottoms and its feed.
    pub warmed: Exchanged,
    /// The second heater gives its `reboiler_w`.
    pub settled: Settled,
    pub came_k: f64,
}

pub struct TreaterKernel<'a> {
    spec: KernelSpec,
    duty: Duty,
    books: Books<'a>,
    hydrogen: ComponentIx,
}

/// An exchanger's failure in the network's words.
fn crossed(error: HeaterError) -> ModelError {
    match error {
        HeaterError::Stream(error) => error,
        HeaterError::Crosses { kelvin } => ModelError::OutsideRange {
            variable: "feed_k_where_the_exchanger_is_as_warm_as_what_warms_it",
            value: kelvin,
            supported: [0.0, 0.0],
        },
        HeaterError::InvalidHeater | HeaterError::Flue(_) => ModelError::InvalidOperation,
    }
}

impl<'a> TreaterKernel<'a> {
    /// `hydrogen` is the network's component for it, which the books must know.
    pub fn new(
        source: &EnergyCard,
        duty: Duty,
        books: Books<'a>,
        hydrogen: ComponentIx,
    ) -> Result<Self, ModelError> {
        let known = books.oils().of().iter().any(|(ix, _)| *ix == hydrogen);
        if !duty.sound() || !known {
            return Err(ModelError::InvalidOperation);
        }
        let trays = duty.trays;
        let numbers = [
            duty.feed_k,
            duty.warmed_k,
            duty.inlet_k,
            duty.outlet_k,
            duty.bed_pa,
            duty.hydrogen_mol_kg,
            trays.count as f64,
            trays.feed as f64,
            trays.top_pa,
            trays.bottom_pa,
            trays.condenser_pa.unwrap_or(trays.top_pa),
            duty.efficiency,
            duty.stripped_k,
            duty.reflux,
            duty.vapor,
            duty.came_pa,
            f64::from(hydrogen.0),
        ];
        let card = books.bind(
            source,
            "forl.flowsheet.naphtha-treater-card.provisional.v1",
            &numbers,
        )?;
        let spec = KernelSpec {
            card,
            rung: Rung::L2,
            inlet_count: 2,
            outlet_count: 3,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate()?;
        Ok(Self {
            spec,
            duty,
            books,
            hydrogen,
        })
    }

    pub fn duty(&self) -> &Duty {
        &self.duty
    }

    /// The hydrogen that this naphtha takes up in the drum, and what the gas above it holds, mole for mole of gas. `light` is hydrogen's place.
    fn drum(
        &self,
        oils: &Hydrocarbons,
        naphtha: &[f64],
        light: usize,
    ) -> Result<(f64, Vec<f64>), ModelError> {
        let (kelvin, pascal) = (self.duty.feed_k, self.duty.bed_pa);
        let all: f64 = naphtha.iter().sum();
        let mut gas = vec![0.0; naphtha.len()];
        gas[light] = 1.0; // numbers: exact
        let mut liquid = naphtha.to_vec();
        for _ in 0..TURNS {
            let ratios = oils.ratios(kelvin, pascal, &liquid, &gas)?;
            let whole = all + liquid[light];
            for ((gas, liquid), ratio) in gas.iter_mut().zip(&liquid).zip(&ratios) {
                *gas = ratio * liquid / whole;
            }
            gas[light] = 0.0;
            // The rest of the gas is hydrogen, and so much of it must be in the liquid.
            gas[light] = 1.0 - gas.iter().sum::<f64>(); // numbers: exact
            let share = gas[light] / ratios[light];
            if !(share > 0.0 && share < 1.0) {
                // The naphtha boils in this drum by itself.
                return Err(ModelError::OutsideRange {
                    variable: "drum_hydrogen",
                    value: share,
                    supported: [0.0, 1.0], // numbers: exact
                });
            }
            let dissolved = all * share / (1.0 - share); // numbers: exact
            let change = (dissolved - liquid[light]).abs();
            liquid[light] = dissolved;
            if change <= SETTLED * dissolved {
                return Ok((dissolved, gas));
            }
        }
        Err(ModelError::NoConvergence)
    }

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<TreaterRun, ModelError> {
        check_inputs(&self.spec, layout, inputs, opening_holdup)?;
        check_flow_inlets(layout, inputs, self.spec.card.reference())?;
        let [naphtha, header] = inputs else {
            return Err(ModelError::InvalidOperation);
        };
        let (duty, books) = (&self.duty, &self.books);
        let of = books.oils().of();
        let moles = books.oils().moles(&naphtha.inventory)?;
        let mut light = of.iter().filter(|(ix, _)| *ix == self.hydrogen);
        let light = light.next().map_or(0, |(_, here)| here.start);
        let kept = |i: &usize| moles[*i] > 0.0 || *i == light;
        let present: Vec<usize> = (0..moles.len()).filter(kept).collect();
        let place = present.iter().position(|i| *i == light).unwrap_or(0);
        if present.len() < 2 || moles[light] > 0.0 {
            return Err(ModelError::InvalidOperation);
        }
        let all: Vec<_> = books.oils().substances().names().collect();
        let names: Vec<_> = present.iter().map(|i| all[*i]).collect();
        let oils = Hydrocarbons::new(&names)?;
        let raw: Vec<f64> = present.iter().map(|i| moles[*i]).collect();
        let raw_kg = dot(&raw, oils.kg_mol());
        // Back in the order of the books.
        let whole = |some: &[f64]| {
            let mut whole = vec![0.0; moles.len()];
            for (i, n) in present.iter().zip(some) {
                whole[*i] = *n;
            }
            whole
        };

        // Around the bed.
        let (dissolved_mol, gas) = self.drum(&oils, &raw, place)?;
        let round = duty.hydrogen_mol_kg * raw_kg / gas[place];
        let round_mol: Vec<f64> = gas.iter().map(|share| round * share).collect();
        let mut liquid = raw.clone();
        liquid[place] = dissolved_mol;
        let charge: Vec<f64> = liquid.iter().zip(&round_mol).map(|(n, m)| n + m).collect();
        let total: f64 = charge.iter().sum();
        let records = whole(&charge);
        let heat = |kelvin: f64| -> Result<f64, ModelError> {
            let last = kelvin.min(RANGE_K[1]);
            let rest = total * oils.split(last, duty.bed_pa, &charge)?.j_mol;
            if kelvin <= last {
                return Ok(rest);
            }
            let above = books.record_j(layout, &records, kelvin)?;
            Ok(rest + above - books.record_j(layout, &records, last)?)
        };
        let cold_j = heat(duty.feed_k)?;
        let closer = duty.outlet_k - duty.warmed_k;
        let exchanged =
            exchange_boiling(&heat, cold_j, &heat, duty.outlet_k, closer).map_err(crossed)?;
        let charge_j = heat(duty.inlet_k)? - heat(duty.warmed_k)?;
        let cooled_j = heat(duty.outlet_k)? - exchanged.joule - cold_j;
        let last = duty.warmed_k.min(RANGE_K[1]);
        let boiled = oils.split(last, duty.bed_pa, &charge)?.vapor;

        // The stripper and its exchanger.
        let fed_kg = dot(&liquid, oils.kg_mol());
        let feed = oils.split(duty.stripped_k, duty.trays.bottom_pa, &liquid)?;
        let boiled_kg = liquid.iter().sum::<f64>() * feed.vapor;
        let boiled_kg = boiled_kg * dot(&feed.vapor_shares, oils.kg_mol());
        let rises_kg = (duty.reflux + duty.vapor) * fed_kg;
        let boiled_feed = LimitUse::new(
            Origin::Physical,
            "stripper-feed-boiled",
            "stripper_feed_that_has_boiled_kg",
            boiled_kg,
            [0.0, rises_kg], // numbers: exact
        );
        if boiled_kg >= rises_kg {
            // The feed alone brings all that rises to the condenser, and the reboiler has nothing to do.
            return Err(boiled_feed.refusal());
        }
        let load = Load {
            feed_kg_s: fed_kg,
            feed_shares: &liquid,
            feed_k: duty.stripped_k,
            feed_pa: None,
            distillate_kg_s: duty.vapor * fed_kg,
            reflux_kg_s: duty.reflux * fed_kg,
            condenser: Condenser::Leaves(duty.vapor * fed_kg),
        };
        let efficiency = Efficiency::Given(duty.efficiency);
        let settled = run(&oils, &duty.trays, &load, efficiency).map_err(refusal)?;
        let bottom_pa = duty.trays.bottom_pa;
        let at_rest = |some: &[f64], kelvin: f64| -> Result<f64, ModelError> {
            let split = oils.split(kelvin, bottom_pa, some)?;
            Ok(some.iter().sum::<f64>() * split.j_mol)
        };
        let feed = |kelvin: f64| at_rest(&liquid, kelvin);
        let bottoms = |kelvin: f64| -> Result<f64, ModelError> {
            // They just boil where they leave the reboiler, so they are a liquid all the way.
            let phase = oils.phase(kelvin, bottom_pa, &settled.bottoms_mol_s, Side::Liquid)?;
            Ok(settled.bottoms_mol_s.iter().sum::<f64>() * phase.j_mol)
        };
        let bottoms_k = settled.kelvin[settled.kelvin.len() - 1];
        let closer = bottoms_k - duty.stripped_k;
        let warmed = exchange_boiling(&feed, feed(duty.feed_k)?, &bottoms, bottoms_k, closer);
        let warmed = warmed.map_err(crossed)?;

        // On the ledger.
        let came_j = books.heat(layout, naphtha, &moles)?;
        let raw_mol: f64 = raw.iter().sum();
        let came_k = oils.with_heat(came_j / raw_mol, duty.came_pa, &raw)?.kelvin;
        let (up, under) = (&settled.distillate_mol_s, &settled.bottoms_mol_s);
        let taken_umol = (dissolved_mol * UMOL).round_ties_even() as i64;
        let mut rows = [Vec::new(), Vec::new()];
        for (ix, here) in of {
            let amount = naphtha.inventory.rows().get(ix);
            let (umol, carry_nmol) = match amount {
                _ if *ix == self.hydrogen => (taken_umol, 0),
                Some(&MaterialAmount::Species { umol, carry_nmol }) => (umol, carry_nmol),
                _ => continue,
            };
            let each = present.iter().zip(up);
            let vapor = each.filter(|(i, _)| here.contains(i)).map(|(_, n)| n);
            let vapor = (vapor.sum::<f64>() * UMOL).round_ties_even() as i64;
            let vapor = vapor.clamp(0, umol.max(0));
            // What is left below a micromole goes with the larger part.
            let larger = usize::from(vapor > umol - vapor);
            for (row, umol) in [(0, umol - vapor), (1, vapor)] {
                let carry_nmol = if row == larger { carry_nmol } else { 0 };
                rows[row].push((*ix, MaterialAmount::Species { umol, carry_nmol }));
            }
        }
        let priced = |some: &[f64], kelvin, pascal, side| -> Result<f64, ModelError> {
            let phase = oils.phase(kelvin, pascal, some, side)?;
            Ok(some.iter().sum::<f64>() * phase.j_mol)
        };
        let top_pa = duty.trays.condenser_pa.unwrap_or(duty.trays.top_pa);
        let joules = [
            priced(under, came_k, duty.came_pa, Side::Liquid)?,
            priced(up, settled.overhead.kelvin, top_pa, Side::Vapor)?,
        ];
        let mut outlets = Vec::with_capacity(3);
        for ((row, some), joules) in rows.into_iter().zip([under, up]).zip(joules) {
            let inventory = StreamInventory::new(layout, row, [])?;
            outlets.push(books.stream(layout, inventory, &whole(some), joules)?);
        }
        outlets.push(books.without(layout, header, self.hydrogen, taken_umol)?);
        let mut heat_j = 0_i128;
        for stream in &outlets {
            heat_j += books.joules(stream)?;
        }
        for stream in inputs {
            heat_j -= books.joules(stream)?;
        }
        let mut output = KernelOutput::transfer(outlets);
        output.heat_into_unit_j = i64::try_from(heat_j).map_err(|_| ModelError::Overflow)?;
        output.limits = tested(
            settled.kelvin.iter().copied().chain([
                settled.overhead.kelvin,
                duty.feed_k,
                duty.stripped_k,
                came_k,
            ]),
            settled
                .pascal
                .iter()
                .copied()
                .chain([top_pa, duty.bed_pa, duty.came_pa]),
        );
        output.limits.push(boiled_feed);
        Ok(TreaterRun {
            output,
            names: names.into_iter().map(str::to_owned).collect(),
            round_mol,
            charge_mol: charge,
            dissolved_mol,
            exchanged,
            boiled,
            charge_j,
            cooled_j,
            warmed,
            settled,
            came_k,
        })
    }
}

impl UnitKernel for TreaterKernel<'_> {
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
