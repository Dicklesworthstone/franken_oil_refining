//! A crude tower as a unit of the network (RC-33.50).
//!
//! The network counts molecules and elements, and [`forl_unitops::crude::tower`] separates slices of a boiling curve. [`Crude`] stands between them: it says
//! in which slices each component boils, and in what shares. The tower gets the weight of every slice from what really flows in, and each component leaves
//! with the products in the proportion in which its slices do.
//!
//! - **What this cannot see.** The parts of one component in different slices have the same formula. A tower that parts them changes how a component boils,
//!   and a stream does not tell the next unit. [`CrudeTowerKernel::residue`] does, for a vacuum tower behind this one.
//! - **Phases.** The network may know a component only as a gas or only as a liquid, because it has no other heat record for it. The first kind leaves with
//!   the gas, whatever the tower says, and the second never does: its part of the gas goes with the naphtha. If the naphtha's own units do not know the
//!   component, its part of the naphtha goes on to the next product. [`CrudeRun::moved_kg`] says how much that is.
//! - **Heat.** The unit takes up what its products carry away less what the crude and the steam brought, so the furnace, the condenser, the pumparounds and
//!   the coolers of the products are one number here. [`CrudeRun::tower`] holds the tower's own.
//! - **Water.** All steam leaves as liquid water. The gas is dry.

use forl_unitops::crude::CrudeError;
use forl_unitops::crude::cuts::Cuts;
use forl_unitops::crude::tower::{Fractionated, Tower};
use forl_unitops::network::caloric::{CaloricPackage, CaloricPhase};
use forl_unitops::network::published::ModelError;
use forl_unitops::network::{
    AtomicWeights, ComponentIx, ComponentLayout, Encoder, EnergyCard, EnergyReferenceMismatch,
    FlowEnthalpyPort, KernelOutput, KernelSpec, MaterialAmount, ProcessHoldup, ProcessStream, Rung,
    SimDurationNs, StreamInventory, UnitKernel, bind_card, check_flow_inlets, check_inputs,
};

/// How far a component's shares may add up to something else than one.
/// numbers: solver
const WHOLE: f64 = 1e-9;
/// How far the steam that comes may differ from the steam that the tower was given, as a share of it.
/// numbers: solver
const STEAM: f64 = 1e-6;
/// Slices of a residue are joined from the light end until together they weigh this share of it.
/// numbers: solver
const TRACE: f64 = 1e-6;

/// The phases in which the network has a heat record for a component.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Known {
    AsBoth,
    AsGas,
    AsLiquid,
    /// As a liquid that no unit behind the naphtha takes.
    AsHeavy,
}

/// Where a component of the network boils.
#[derive(Clone, Debug, PartialEq)]
pub struct Boils {
    pub component: ComponentIx,
    pub known: Known,
    /// Its weight in each slice of the crude, as a share of its own.
    pub shares: Vec<f64>,
}

/// A crude in the network's components.
#[derive(Clone, Debug, PartialEq)]
pub struct Crude {
    slices: Cuts,
    parts: Vec<Boils>,
}

impl Crude {
    /// `slices` say where each slice boils and how dense it is. How much of it there is comes with the stream.
    pub fn new(slices: Cuts, parts: Vec<Boils>) -> Result<Self, ModelError> {
        let whole = |part: &Boils| {
            let all: f64 = part.shares.iter().sum();
            part.shares.len() == slices.kg_h.len()
                && part.shares.iter().all(|share| *share >= 0.0)
                && (all - 1.0).abs() <= WHOLE
        };
        let alone = |(i, part): (usize, &Boils)| {
            let before = &parts[..i];
            before.iter().all(|other| other.component != part.component)
        };
        if parts.is_empty() || !parts.iter().all(whole) || !parts.iter().enumerate().all(alone) {
            return Err(ModelError::InvalidOperation);
        }
        Ok(Self { slices, parts })
    }

    pub fn slices(&self) -> &Cuts {
        &self.slices
    }

    pub fn parts(&self) -> &[Boils] {
        &self.parts
    }
}

/// How the tower runs.
#[derive(Clone, Debug, PartialEq)]
pub struct CrudeOperation {
    pub tower: Tower,
    /// The products' coolers bring all liquids to this temperature. The gas leaves as warm as the condenser is.
    pub cooled_k: f64,
    /// Of the products, Pa.
    pub pascal: f64,
    /// The component that is water.
    pub water: ComponentIx,
    /// The steam in the feed comes as water, in an inlet of its own, and the tower's heater boils it. Otherwise it is a part of the steam.
    pub feed_water: bool,
    /// The length of the accounting interval, which turns its amounts into flows.
    pub interval: SimDurationNs,
}

impl CrudeOperation {
    /// All that comes to the tower as steam, kg/h.
    pub fn steam_kg_h(&self) -> f64 {
        let sides = self.tower.sides.iter().map(|side| side.steam_kg_h);
        let with_oil = self.tower.feed_steam_kg_h - self.water_kg_h();
        self.tower.steam_kg_h + with_oil + sides.sum::<f64>()
    }

    /// All that comes as water, kg/h.
    pub fn water_kg_h(&self) -> f64 {
        if self.feed_water {
            self.tower.feed_steam_kg_h
        } else {
            0.0
        }
    }
}

/// What the kernel's run adds to the ledger's output.
#[derive(Debug)]
pub struct CrudeRun {
    pub output: KernelOutput,
    pub tower: Fractionated,
    /// The crude that the tower got.
    pub slices: Cuts,
    /// What left with the gas because the network knows it only as a gas, with the naphtha because it knows it only as a liquid, and with the product after
    /// the naphtha because it is too heavy for the units behind that, kg of the interval.
    pub moved_kg: [f64; 3],
    /// The same by product, as gas, naphtha, the side products and the residue: what each gets from the others, and what it gives them.
    pub handed_kg: Vec<[f64; 2]>,
}

/// Inlets: the crude, and all steam in one stream. Outlets: gas, naphtha, the side products from the top, the residue, and water.
pub struct CrudeTowerKernel<'a> {
    spec: KernelSpec,
    crude: Crude,
    operation: CrudeOperation,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
}

fn refusal(error: CrudeError) -> ModelError {
    match error {
        CrudeError::InvalidSpecification => ModelError::InvalidOperation,
        CrudeError::OutsideDomain {
            variable,
            value,
            supported,
        } => ModelError::OutsideRange {
            variable,
            value,
            supported,
        },
        CrudeError::NoConvergence { .. } => ModelError::NoConvergence,
        CrudeError::Water(error) => ModelError::Gas(error),
    }
}

impl<'a> CrudeTowerKernel<'a> {
    pub fn new(
        source: &EnergyCard,
        crude: Crude,
        operation: CrudeOperation,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
    ) -> Result<Self, ModelError> {
        let o = &operation;
        let positive = |value: f64| value.is_finite() && value > 0.0;
        let oil = crude.parts.iter().all(|part| part.component != o.water);
        if !(positive(o.cooled_k) && positive(o.pascal) && o.interval.0 > 0 && oil) {
            return Err(ModelError::InvalidOperation);
        }
        if source.reference() != caloric.reference() {
            return Err(ModelError::Reference(EnergyReferenceMismatch {
                expected: source.reference(),
                actual: caloric.reference(),
            }));
        }
        let mut parameters = Encoder::new();
        parameters.field(weights.digest().as_bytes());
        parameters.field(&caloric.identity_bytes());
        parameters.field(&o.water.0.to_le_bytes());
        parameters.field(&o.interval.0.to_le_bytes());
        let mut put = |numbers: &[f64]| {
            parameters.field(&(numbers.len() as u64).to_le_bytes());
            for number in numbers {
                parameters.field(&number.to_bits().to_le_bytes());
            }
        };
        let t = &o.tower;
        put(&[
            o.cooled_k,
            o.pascal,
            t.trays as f64,
            t.feed_tray as f64,
            t.feed_k,
            t.top_pa,
            t.bottom_pa,
            t.condenser_k,
            t.distillate_kg_h,
            t.steam_kg_h,
            t.steam_k,
            t.feed_steam_kg_h,
            t.efficiency,
        ]);
        for side in &t.sides {
            put(&[
                side.tray as f64,
                side.vapor_to as f64,
                side.stripper_trays as f64,
                side.steam_kg_h,
                side.product_kg_h,
            ]);
        }
        for pump in &t.pumparounds {
            put(&[
                pump.tray as f64,
                pump.back_to as f64,
                pump.cooling_k,
                pump.heat_j_h,
            ]);
        }
        let slices = &crude.slices;
        for numbers in [
            &slices.edges_c,
            &slices.boiling_k,
            &slices.gravity,
            &slices.kg_kmol,
        ] {
            put(numbers);
        }
        for part in &crude.parts {
            put(&[f64::from(part.component.0), f64::from(part.known as u8)]);
            put(&part.shares);
        }
        let card = bind_card(
            source,
            "forl.flowsheet.crude-tower-card.provisional.v1",
            &parameters.into_bytes(),
        )?;
        let spec = KernelSpec {
            card,
            rung: Rung::L1,
            inlet_count: 2 + usize::from(operation.feed_water),
            // Gas, naphtha, residue and water beside the side products.
            outlet_count: t.sides.len() + 4,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate()?;
        Ok(Self {
            spec,
            crude,
            operation,
            weights,
            caloric,
        })
    }

    pub fn crude(&self) -> &Crude {
        &self.crude
    }

    pub fn operation(&self) -> &CrudeOperation {
        &self.operation
    }

    /// The residue of a run as the crude of the next tower: where each component still boils in it. The slices are the same, but for the lightest: there
    /// so little is left that they are joined, and boil like the heaviest of them.
    pub fn residue(&self, run: &CrudeRun, known: Known) -> Result<Crude, ModelError> {
        let left = &run.tower.residue.cuts;
        let whole: f64 = left.iter().sum();
        let mut over = 0.0;
        let first = left.iter().position(|kg_h| {
            over += kg_h;
            over >= TRACE * whole
        });
        let first = first.ok_or(ModelError::InvalidOperation)?;
        let join = |all: &[f64]| -> Vec<f64> {
            let light = all[..=first].iter().sum();
            std::iter::once(light)
                .chain(all[first + 1..].iter().copied())
                .collect()
        };
        let slices = Cuts {
            edges_c: run.slices.edges_c[first..].to_vec(),
            boiling_k: run.slices.boiling_k[first..].to_vec(),
            gravity: run.slices.gravity[first..].to_vec(),
            kg_kmol: run.slices.kg_kmol[first..].to_vec(),
            kg_h: join(left),
            watson: run.slices.watson,
        };
        let stays = |part: &Boils| {
            let each = part.shares.iter().zip(left).zip(&run.slices.kg_h);
            let each: Vec<f64> = each
                .map(|((share, kg_h), all)| share * kg_h / all)
                .collect();
            let all: f64 = each.iter().sum();
            (all > 0.0).then(|| Boils {
                component: part.component,
                known,
                shares: join(&each).into_iter().map(|share| share / all).collect(),
            })
        };
        Crude::new(slices, self.crude.parts.iter().filter_map(stays).collect())
    }

    /// The slices of the crude that comes, and the kilograms of each component in it.
    fn slices(
        &self,
        layout: &ComponentLayout,
        oil: &StreamInventory,
    ) -> Result<(Cuts, Vec<f64>), ModelError> {
        let hours = self.operation.interval.0 as f64 / 3.6e12; // numbers: exact
        let mut kilograms = vec![0.0; self.crude.parts.len()];
        for (ix, femtograms) in oil.cut_masses_fg(layout, self.weights)? {
            match self.crude.parts.iter().position(|p| p.component == ix) {
                Some(i) => kilograms[i] = femtograms as f64 / 1e18, // numbers: exact
                None if femtograms == 0 => {}
                None => return Err(ModelError::UncharacterizedComponent(ix)),
            }
        }
        let mut slices = self.crude.slices.clone();
        slices.kg_h.fill(0.0);
        for (part, kg) in self.crude.parts.iter().zip(&kilograms) {
            for (all, share) in slices.kg_h.iter_mut().zip(&part.shares) {
                *all += share * kg / hours;
            }
        }
        // The tower divides by the weight of a slice.
        if slices.kg_h.iter().any(|kg_h| *kg_h <= 0.0) {
            return Err(ModelError::OutsideRange {
                variable: "crude_kg_h of a slice",
                value: 0.0,
                supported: [f64::MIN_POSITIVE, f64::MAX],
            });
        }
        Ok((slices, kilograms))
    }

    /// Steam and water must be water and nothing else, and as much as the tower was given.
    fn check_water(
        &self,
        layout: &ComponentLayout,
        (variable, steam): (&'static str, &StreamInventory),
        wanted: f64,
    ) -> Result<(), ModelError> {
        let mut kilograms = 0.0;
        for (ix, femtograms) in steam.cut_masses_fg(layout, self.weights)? {
            if ix == self.operation.water {
                kilograms = femtograms as f64 / 1e18; // numbers: exact
            } else if femtograms != 0 {
                return Err(ModelError::UncharacterizedComponent(ix));
            }
        }
        let hours = self.operation.interval.0 as f64 / 3.6e12; // numbers: exact
        let found = kilograms / hours;
        let supported = [wanted * (1.0 - STEAM), wanted * (1.0 + STEAM)];
        if (supported[0]..=supported[1]).contains(&found) {
            Ok(())
        } else {
            Err(ModelError::OutsideRange {
                variable,
                value: found,
                supported,
            })
        }
    }

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<CrudeRun, ModelError> {
        let o = &self.operation;
        check_inputs(&self.spec, layout, inputs, opening_holdup)?;
        let reference = self.spec.card.reference();
        check_flow_inlets(layout, inputs, reference)?;
        for stream in inputs {
            if stream.inventory.traces().values().any(|&n| n != 0) {
                return Err(ModelError::TraceInventory);
            }
        }
        let [oil, steam] = [&inputs[0].inventory, &inputs[1].inventory];
        self.check_water(layout, ("steam_kg_h", steam), o.steam_kg_h())?;
        let mut water = steam.clone();
        if let Some(liquid) = inputs.get(2).map(|stream| &stream.inventory) {
            self.check_water(layout, ("water_kg_h", liquid), o.water_kg_h())?;
            water = StreamInventory::mix(layout, &[water, liquid.clone()])?;
        }
        let (slices, kilograms) = self.slices(layout, oil)?;
        let found = o.tower.fractionate(&slices).map_err(refusal)?;

        // Gas, naphtha, the side products, and the residue last.
        let products: Vec<&[f64]> = [&found.gas, &found.distillate.cuts]
            .into_iter()
            .chain(found.sides.iter().map(|side| &side.cuts))
            .chain([&found.residue.cuts])
            .map(Vec::as_slice)
            .collect();
        let mut rows = vec![Vec::new(); products.len()];
        let mut moved_kg = [0.0; 3];
        let mut handed_kg = vec![[0.0; 2]; products.len()];
        for (part, kg) in self.crude.parts.iter().zip(kilograms) {
            let Some(&amount) = oil.rows().get(&part.component) else {
                continue;
            };
            let leaves = |product: &&[f64]| -> f64 {
                let slice = part.shares.iter().zip(*product).zip(&slices.kg_h);
                slice.map(|((share, kg_h), all)| share * kg_h / all).sum()
            };
            let let_go: Vec<f64> = products.iter().map(leaves).collect();
            let mut shares = let_go.clone();
            match part.known {
                Known::AsBoth => {}
                Known::AsGas => {
                    moved_kg[0] += kg * shares[1..].iter().sum::<f64>();
                    shares.fill(0.0);
                    shares[0] = 1.0;
                }
                Known::AsLiquid => {
                    moved_kg[1] += kg * shares[0];
                    shares[1] += std::mem::take(&mut shares[0]);
                }
                Known::AsHeavy => {
                    let light = std::mem::take(&mut shares[0]) + std::mem::take(&mut shares[1]);
                    moved_kg[2] += kg * light;
                    shares[2] += light;
                }
            }
            for ((handed, share), let_go) in handed_kg.iter_mut().zip(&shares).zip(let_go) {
                let more = kg * (share - let_go);
                handed[usize::from(more < 0.0)] += more.abs();
            }
            for (row, amount) in rows.iter_mut().zip(divided(amount, &shares)) {
                // The network could not price a phase that it does not know, not even an empty one.
                if !empty(amount) {
                    row.push((part.component, amount));
                }
            }
        }

        let mut outlets = Vec::with_capacity(self.spec.outlet_count);
        let mut leaves = |inventory: StreamInventory, kelvin, phase| -> Result<(), ModelError> {
            let priced =
                self.caloric
                    .evaluate(layout, &inventory, self.weights, kelvin, o.pascal, phase)?;
            outlets.push(ProcessStream {
                inventory,
                enthalpy: priced.enthalpy,
            });
            Ok(())
        };
        for (i, row) in rows.into_iter().enumerate() {
            let inventory = StreamInventory::new(layout, row, [])?;
            if i == 0 {
                leaves(inventory, o.tower.condenser_k, CaloricPhase::Vapor)?;
            } else {
                leaves(inventory, o.cooled_k, CaloricPhase::Liquid)?;
            }
        }
        leaves(water, o.cooled_k, CaloricPhase::Liquid)?;

        let mut heat = 0_i128;
        for stream in &outlets {
            heat += i128::from(stream.flow_enthalpy_on(reference)?);
        }
        for stream in inputs {
            heat -= i128::from(stream.flow_enthalpy_on(reference)?);
        }
        let mut output = KernelOutput::transfer(outlets);
        output.heat_into_unit_j = i64::try_from(heat).map_err(|_| ModelError::Overflow)?;
        output.limits = found.limits.clone();
        Ok(CrudeRun {
            output,
            tower: found,
            slices,
            moved_kg,
            handed_kg,
        })
    }
}

fn empty(amount: MaterialAmount) -> bool {
    match amount {
        MaterialAmount::Species { umol, carry_nmol } => umol == 0 && carry_nmol == 0,
        MaterialAmount::Attributed { bulk_umol, ash_ug } => bulk_umol == [0; 7] && ash_ug == 0,
    }
}

/// An amount in parts, each in whole counts. The largest part takes what is left over, so nothing gets lost and none falls below zero.
fn divided(amount: MaterialAmount, shares: &[f64]) -> Vec<MaterialAmount> {
    let largest = (0..shares.len())
        .max_by(|&a, &b| shares[a].total_cmp(&shares[b]))
        .unwrap_or(0);
    let count = |all: i64| -> Vec<i64> {
        let mut left = all;
        let mut parts = vec![0; shares.len()];
        for (i, share) in shares.iter().enumerate() {
            if i != largest {
                parts[i] = ((all as f64 * share).round_ties_even() as i64).clamp(0, left.max(0));
                left -= parts[i];
            }
        }
        parts[largest] = left;
        parts
    };
    match amount {
        MaterialAmount::Species { umol, carry_nmol } => count(umol)
            .into_iter()
            .enumerate()
            .map(|(i, umol)| MaterialAmount::Species {
                umol,
                carry_nmol: if i == largest { carry_nmol } else { 0 },
            })
            .collect(),
        MaterialAmount::Attributed { bulk_umol, ash_ug } => {
            let elements = bulk_umol.map(count);
            let ash = count(ash_ug);
            (0..shares.len())
                .map(|i| MaterialAmount::Attributed {
                    bulk_umol: std::array::from_fn(|e| elements[e][i]),
                    ash_ug: ash[i],
                })
                .collect()
        }
    }
}

impl UnitKernel for CrudeTowerKernel<'_> {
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
