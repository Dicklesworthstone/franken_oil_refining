//! A light column as a unit of the network (RC-33.47).
//!
//! The network asks for products: what the bottoms may still hold or how much goes overhead, how much of it comes back as reflux, and how much of it leaves
//! as vapor. [`super::run`] asks for weights. So the kernel runs the column with one pair of weights after the other, each from where the last one settled,
//! until the products are the ones that were asked for.
//!
//! [`Books`] stand between the network's components and heats and those of the equation of state. The products are counted in whole micromoles, and what
//! rounding leaves goes to the largest of the three, so nothing gets lost.

use super::{ColumnError, Condenser, Efficiency, Load, Settled, Trays, dot, run, run_from};
use crate::oils::{Books, UMOL, refusal, tested};
use forl_unitops::network::hydrocarbons::{Hydrocarbons, Side};
use forl_unitops::network::published::ModelError;
use forl_unitops::network::{
    ComponentIx, ComponentLayout, EnergyCard, KernelOutput, KernelSpec, MaterialAmount,
    ProcessHoldup, ProcessStream, Rung, StreamInventory, UnitKernel, check_flow_inlets,
    check_inputs,
};

/// How near the products must come to what was asked for, as a part of it.
/// numbers: solver
const SOUGHT: f64 = 1e-8;
/// numbers: solver
const ROUNDS: usize = 40;
/// The most that the overhead's weight changes from one run to the next, as a part of it.
/// numbers: solver
const FARTHEST: f64 = 0.1;
/// What the solver's own remainder may move in one component, micromoles and a part of the component.
/// numbers: solver
const REMAINDER: [f64; 2] = [3.0, 1e-9];

/// Where the column cuts its feed.
#[derive(Clone, Debug, PartialEq)]
pub enum Cut {
    /// This part of the bottoms' weight still consists of these components.
    Leaves(Vec<ComponentIx>, f64),
    /// This part of the feed's weight goes overhead.
    Overhead(f64),
}

/// In what state the feed comes to its tray.
#[derive(Clone, Debug, PartialEq)]
pub enum Feed {
    /// With the heat that it brings, through a valve if it has a higher pressure.
    AsItComes,
    /// Warmed until it would boil without these components, which no liquid can hold there. The column's heat counts this too.
    Boiling(Vec<ComponentIx>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Duty {
    pub trays: Trays,
    pub efficiency: Efficiency,
    pub feed: Feed,
    pub cut: Cut,
    /// Moles of reflux for each mole that leaves overhead, liquid and vapor together.
    pub reflux: f64,
    /// The part of the overhead's weight that leaves as vapor. With 0 the column has no outlet for it.
    pub vapor: f64,
}

/// What the kernel's run adds to the ledger's output.
#[derive(Debug)]
pub struct ColumnRun {
    /// Bottoms, distillate and, if the duty asks for it, vapor.
    pub output: KernelOutput,
    /// The names of the substances that the feed holds, in the order in which `settled` has them.
    pub names: Vec<String>,
    /// Moles and joules of the interval, where [`Settled`] speaks of a second.
    pub settled: Settled,
    /// The heat that warms the feed before the column, J.
    pub warming_j: f64,
}

pub struct ColumnKernel<'a> {
    spec: KernelSpec,
    duty: Duty,
    books: Books<'a>,
}

impl<'a> ColumnKernel<'a> {
    pub fn new(source: &EnergyCard, duty: Duty, books: Books<'a>) -> Result<Self, ModelError> {
        let part = |x: f64| x.is_finite() && (0.0..1.0).contains(&x);
        let known = |list: &[ComponentIx]| {
            let of = books.oils().of();
            list.iter()
                .all(|ix| of.iter().any(|(known, _)| known == ix))
        };
        let (cut, share, listed) = match &duty.cut {
            Cut::Leaves(list, share) => (0.0, *share, list.as_slice()),
            Cut::Overhead(share) => (1.0, *share, &[][..]),
        };
        let without = match &duty.feed {
            Feed::AsItComes => None,
            Feed::Boiling(without) => Some(without.as_slice()),
        };
        let sound = duty.trays.sound()
            && part(duty.vapor)
            && part(share)
            && share > 0.0
            && duty.reflux.is_finite()
            && duty.reflux > 0.0
            && known(listed)
            && known(without.unwrap_or(&[]));
        if !sound {
            return Err(ModelError::InvalidOperation);
        }
        let trays = duty.trays;
        let mut numbers = vec![
            trays.count as f64,
            trays.feed as f64,
            trays.top_pa,
            trays.bottom_pa,
            trays.condenser_pa.unwrap_or(trays.top_pa),
            match duty.efficiency {
                Efficiency::OConnell => 0.0,
                Efficiency::Given(part) => part,
            },
            duty.reflux,
            duty.vapor,
            cut,
            share,
            listed.len() as f64,
        ];
        numbers.extend(listed.iter().map(|ix| f64::from(ix.0)));
        numbers.push(without.map_or(-1.0, |list| list.len() as f64));
        numbers.extend(without.into_iter().flatten().map(|ix| f64::from(ix.0)));
        let card = books.bind(
            source,
            "forl.flowsheet.light-column-card.provisional.v1",
            &numbers,
        )?;
        let spec = KernelSpec {
            card,
            rung: Rung::L2,
            inlet_count: 1,
            outlet_count: if duty.vapor > 0.0 { 3 } else { 2 },
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate()?;
        Ok(Self { spec, duty, books })
    }

    pub fn duty(&self) -> &Duty {
        &self.duty
    }

    /// Which of these substances stand for one of these components.
    fn listed(&self, list: &[ComponentIx], present: &[usize]) -> Vec<bool> {
        let of = self.books.oils().of();
        let holds = |i: &usize| {
            let mut found = of.iter().filter(|(ix, _)| list.contains(ix));
            found.any(|(_, here)| here.contains(i))
        };
        present.iter().map(holds).collect()
    }

    /// The column whose weights give the products that the duty asks for.
    fn seek(
        &self,
        oils: &Hydrocarbons,
        feed: &[f64],
        feed_k: f64,
        present: &[usize],
    ) -> Result<Settled, ColumnError> {
        let (duty, kg_mol) = (&self.duty, oils.kg_mol());
        let feed_kg = dot(feed, kg_mol);
        let mut held = Vec::new();
        let mut overhead_kg = match &duty.cut {
            Cut::Overhead(share) => share * feed_kg,
            Cut::Leaves(list, share) => {
                held = self.listed(list, present);
                // At first everything that is as light as they are goes overhead.
                let listed = oils.critical_k().zip(&held).filter(|(_, held)| **held);
                let last = listed.map(|(k, _)| k).fold(0.0, f64::max);
                let each = feed.iter().zip(kg_mol).zip(oils.critical_k());
                let light = each.filter(|(_, k)| *k <= last).map(|((n, kg), _)| n * kg);
                (light.sum::<f64>() - share * feed_kg) / (1.0 - share)
            }
        };
        if !(overhead_kg > 0.0 && overhead_kg < feed_kg) {
            return Err(ColumnError::NothingLeft);
        }
        let mut reflux_kg = duty.reflux * overhead_kg;
        let mut before: Option<[f64; 2]> = None;
        let mut near: Option<Settled> = None;
        for _ in 0..ROUNDS {
            let load = Load {
                feed_kg_s: feed_kg,
                feed_shares: feed,
                feed_k,
                feed_pa: None,
                distillate_kg_s: overhead_kg,
                reflux_kg_s: reflux_kg,
                condenser: Condenser::Leaves(duty.vapor * overhead_kg),
            };
            let now = match &near {
                None => run(oils, &duty.trays, &load, duty.efficiency)?,
                Some(near) => run_from(near, oils, &duty.trays, &load, duty.efficiency)?,
            };
            let up: f64 = now.distillate_mol_s.iter().sum();
            let asked = duty.reflux * up * dot(&now.overhead.liquid_shares, kg_mol);
            let mut miss = 0.0;
            let mut step = 0.0;
            if let Cut::Leaves(_, share) = &duty.cut {
                let bottoms = now.bottoms_mol_s.iter().zip(kg_mol).zip(&held);
                let still = bottoms
                    .filter(|(_, held)| **held)
                    .map(|((n, kg), _)| n * kg);
                let under_kg = feed_kg - overhead_kg;
                miss = still.sum::<f64>() / under_kg / share - 1.0;
                // What is too much below goes overhead. From the second time on, the last two runs say how much of the change does.
                let whole = miss * share * under_kg;
                let line = before.map(|[kg, was]| miss * (overhead_kg - kg) / (was - miss));
                let line = line.filter(|step| step.is_finite() && step * miss > 0.0);
                let farthest = FARTHEST * overhead_kg;
                step = line.unwrap_or(whole).clamp(-farthest, farthest);
                before = Some([overhead_kg, miss]);
            }
            if (asked / reflux_kg - 1.0).abs() < SOUGHT && miss.abs() < SOUGHT {
                return Ok(now);
            }
            reflux_kg = asked;
            overhead_kg += step;
            near = Some(now);
        }
        Err(ColumnError::NotSettled)
    }

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<ColumnRun, ModelError> {
        check_inputs(&self.spec, layout, inputs, opening_holdup)?;
        check_flow_inlets(layout, inputs, self.spec.card.reference())?;
        let [stream] = inputs else {
            return Err(ModelError::InvalidOperation);
        };
        let books = &self.books;
        let moles = books.oils().moles(&stream.inventory)?;
        let present: Vec<usize> = (0..moles.len()).filter(|i| moles[*i] > 0.0).collect();
        if present.len() < 2 {
            return Err(refusal(ColumnError::InvalidOperation));
        }
        let all: Vec<_> = books.oils().substances().names().collect();
        let names: Vec<_> = present.iter().map(|i| all[*i]).collect();
        let feed: Vec<f64> = present.iter().map(|i| moles[*i]).collect();
        let oils = Hydrocarbons::new(&names)?;

        let (trays, total) = (&self.duty.trays, feed.iter().sum::<f64>());
        let feed_pa = trays.pascal()[trays.row()];
        let comes_j = books.heat(layout, stream, &moles)?;
        let feed_k = match &self.duty.feed {
            Feed::AsItComes => oils.with_heat(comes_j / total, feed_pa, &feed)?.kelvin,
            Feed::Boiling(without) => {
                let out = self.listed(without, &present);
                let rest = feed.iter().zip(out);
                let rest: Vec<f64> = rest.map(|(n, out)| if out { 0.0 } else { *n }).collect();
                oils.boils(feed_pa, &rest)?.0
            }
        };
        let settled = self.seek(&oils, &feed, feed_k, &present).map_err(refusal)?;

        // Moles and heat of bottoms, distillate and vapor.
        let last = settled.kelvin.len() - 1;
        let over = &settled.overhead;
        let condenser_pa = trays.condenser_pa.unwrap_or(trays.top_pa);
        let gas = settled.vapor_mol_s[0] * over.vapor;
        let vapor: Vec<f64> = over.vapor_shares.iter().map(|y| gas * y).collect();
        let liquid = settled.distillate_mol_s.iter().zip(&vapor);
        let liquid: Vec<f64> = liquid.map(|(all, gas)| all - gas).collect();
        let priced = |moles: Vec<f64>, kelvin, pascal, side| -> Result<_, ModelError> {
            let j_mol = oils.phase(kelvin, pascal, &moles, side)?.j_mol;
            let joules = moles.iter().sum::<f64>() * j_mol;
            Ok((moles, joules))
        };
        let mut phases = vec![
            priced(
                settled.bottoms_mol_s.clone(),
                settled.kelvin[last],
                settled.pascal[last],
                Side::Liquid,
            )?,
            priced(liquid, over.kelvin, condenser_pa, Side::Liquid)?,
        ];
        if self.duty.vapor > 0.0 {
            phases.push(priced(vapor, over.kelvin, condenser_pa, Side::Vapor)?);
        }

        let mut rows = vec![Vec::new(); phases.len()];
        for (ix, here) in books.oils().of() {
            let amount = stream.inventory.rows().get(ix);
            let Some(&MaterialAmount::Species { umol, carry_nmol }) = amount else {
                continue;
            };
            let of = |moles: &[f64]| -> f64 {
                let each = present.iter().zip(moles);
                each.filter(|(i, _)| here.contains(i)).map(|(_, n)| n).sum()
            };
            let whole = |moles: &[f64]| (of(moles) * UMOL).round_ties_even().max(0.0) as i64;
            let mut parts: Vec<i64> = phases.iter().map(|(moles, _)| whole(moles)).collect();
            let rest = umol - parts.iter().sum::<i64>();
            if rest.unsigned_abs() as f64 > REMAINDER[0] + REMAINDER[1] * umol as f64 {
                return Err(ModelError::NoConvergence);
            }
            let largest = (0..parts.len()).max_by_key(|i| parts[*i]).unwrap_or(0);
            parts[largest] += rest;
            for (i, (row, umol)) in rows.iter_mut().zip(parts).enumerate() {
                let carry_nmol = if i == largest { carry_nmol } else { 0 };
                row.push((*ix, MaterialAmount::Species { umol, carry_nmol }));
            }
        }
        let mut heat = -books.joules(stream)?;
        let mut outlets = Vec::with_capacity(phases.len());
        for (row, (some, joules)) in rows.into_iter().zip(&phases) {
            let mut moles = vec![0.0; moles.len()];
            for (i, n) in present.iter().zip(some) {
                moles[*i] = *n;
            }
            let inventory = StreamInventory::new(layout, row, [])?;
            let outlet = books.stream(layout, inventory, &moles, *joules)?;
            heat += books.joules(&outlet)?;
            outlets.push(outlet);
        }
        let mut output = KernelOutput::transfer(outlets);
        output.heat_into_unit_j = i64::try_from(heat).map_err(|_| ModelError::Overflow)?;
        output.limits = tested(
            settled.kelvin.iter().copied().chain([over.kelvin, feed_k]),
            settled.pascal.iter().copied().chain([condenser_pa]),
        );
        Ok(ColumnRun {
            output,
            names: names.into_iter().map(str::to_owned).collect(),
            warming_j: match self.duty.feed {
                Feed::AsItComes => 0.0,
                Feed::Boiling(_) => settled.feed.j_mol * total - comes_j,
            },
            settled,
        })
    }
}

impl UnitKernel for ColumnKernel<'_> {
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
