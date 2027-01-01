//! The gas plant as a unit of the network (RC-33.68).
//!
//! Gases come from any number of units, then the raw gasoline, then the oil that washes the gas. The dry gas leaves first, then the LPG, the gasoline and the
//! wash oil. Of both oils the network knows only the elements: the cuts of their boiling curves stand for them in here ([`Oils::with_oils`]).
//!
//! The wash oil takes gasoline and some lighter gas out of the dry gas and goes back to the cracker's main fractionator, which nobody calculates here. The
//! unit has that tower inside: it hands the gas back and lets the oil go as cool as it came ([`super::Wash`]).
//!
//! The unit's heat is heat and work together: both reboilers, the condenser, the side coolers, the compressor in front of the drum with its coolers, the
//! pumps, and what the fractionator would do.

use super::{Absorber, Desorber, Plant, Run, Stabilizer, Wash};
use crate::oils::{Books, Oil, Oils, refusal, tested};
use crate::staged::{Settled, dot};
use forl_unitops::network::caloric::CaloricPackage;
use forl_unitops::network::hydrocarbons::{Hydrocarbons, Side};
use forl_unitops::network::limits::{LimitUse, Origin};
use forl_unitops::network::published::ModelError;
use forl_unitops::network::{
    AtomicWeights, ComponentIx, ComponentLayout, EnergyCard, KernelOutput, KernelSpec,
    MaterialAmount, ProcessHoldup, ProcessStream, Rung, StreamInventory, UnitKernel,
    check_flow_inlets, check_inputs,
};

/// What the solver's own remainder may move in one component, as a part of all molecules that come.
/// numbers: solver
const REMAINDER: f64 = 1e-8;

/// The second absorber as the plant's owner sees it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WashDuty {
    pub stages: usize,
    pub pascal: f64,
    pub oil_k: f64,
    /// Kilograms of oil for each kilogram of gas that comes to be washed.
    pub oil_kg_kg: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Duty {
    /// The raw gasoline's temperature on its stage, K.
    pub gasoline_k: f64,
    pub drum_k: f64,
    pub drum_pa: f64,
    /// Its finished gasoline comes back as cool as the gasoline that leaves the unit.
    pub absorber: Absorber,
    pub desorber: Desorber,
    pub stabilizer: Stabilizer,
    pub wash: WashDuty,
}

/// What the kernel's run adds to the ledger's output. Moles and joules of the interval, where [`Run`] and [`Settled`] speak of a second. The substances
/// come in the order of [`GasPlantKernel::oils`]. [`Run`] knows nothing of the wash oil's, which are the last ones.
#[derive(Debug)]
pub struct GasPlantRun {
    /// Dry gas, LPG, gasoline and wash oil.
    pub output: KernelOutput,
    pub run: Run,
    pub washed: Settled,
    /// The oil that washes. The rest of what came passes by.
    pub oil_mol: Vec<f64>,
}

pub struct GasPlantKernel<'a> {
    spec: KernelSpec,
    duty: Duty,
    books: Books<'a>,
    /// Without the wash oil.
    inside: Hydrocarbons,
}

impl<'a> GasPlantKernel<'a> {
    /// `parts` say which substances stand for each gas, `oils` are the raw gasoline and the wash oil, and `datum_k` is that of [`Books`].
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        source: &EnergyCard,
        layout: &ComponentLayout,
        gases: usize,
        duty: Duty,
        parts: &[(ComponentIx, Vec<(&str, f64)>)],
        oils: [Oil; 2],
        datum_k: f64,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
    ) -> Result<Self, ModelError> {
        let w = duty.wash;
        let positive = [w.pascal, w.oil_k, w.oil_kg_kg, duty.gasoline_k];
        if gases == 0 || w.stages < 2 || !positive.iter().all(|x| x.is_finite() && *x > 0.0) {
            return Err(ModelError::InvalidOperation);
        }
        let names: Vec<&str> = parts.iter().flat_map(|p| p.1.iter().map(|s| s.0)).collect();
        let inside = Hydrocarbons::with_cuts(&names, &oils[0].1)?;
        let (a, d, s) = (&duty.absorber, &duty.desorber, &duty.stabilizer);
        let counts = [
            gases,
            a.stages,
            a.gasoline_stage,
            d.stages,
            s.stages,
            s.feed_stage,
            w.stages,
        ];
        let mut numbers: Vec<f64> = counts.iter().map(|n| *n as f64).collect();
        numbers.extend(positive);
        numbers.extend([duty.drum_k, duty.drum_pa, a.pascal, a.returns_k, a.left]);
        numbers.extend([d.pascal, d.left, s.pascal, s.over, s.left]);
        for (stage, kelvin) in &a.coolers {
            numbers.extend([*stage as f64, *kelvin]);
        }
        for cut in oils.iter().flat_map(|oil| &oil.1) {
            numbers.extend([cut.boils_k, cut.gravity, cut.kg_mol]);
        }
        let known = Oils::with_oils(layout, weights, parts, &oils)?;
        let books = Books::new(known, datum_k, weights, caloric);
        let card = books.bind(
            source,
            "forl.flowsheet.gas-plant-card.provisional.v1",
            &numbers,
        )?;
        let spec = KernelSpec {
            card,
            rung: Rung::L2,
            inlet_count: gases + 2,
            outlet_count: 4,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate()?;
        Ok(Self {
            spec,
            duty,
            books,
            inside,
        })
    }

    pub fn duty(&self) -> &Duty {
        &self.duty
    }

    pub fn oils(&self) -> &Hydrocarbons {
        self.books.oils().substances()
    }

    /// Moles of each of them in an inlet.
    pub fn moles(&self, inventory: &StreamInventory) -> Result<Vec<f64>, ModelError> {
        self.books.oils().moles(inventory)
    }

    /// How a component's whole amount goes to the outlets, in these proportions. What rounding leaves goes with the largest part.
    fn divide(total: i64, parts: &[f64; 4]) -> [i64; 4] {
        let all: f64 = parts.iter().sum();
        // Nothing divided by nothing counts as nothing.
        let mut whole = parts.map(|part| (total as f64 * part / all).round_ties_even() as i64);
        whole[largest(parts)] += total - whole.iter().sum::<i64>();
        whole
    }

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<GasPlantRun, ModelError> {
        check_inputs(&self.spec, layout, inputs, opening_holdup)?;
        check_flow_inlets(layout, inputs, self.spec.card.reference())?;
        let (books, duty, wash) = (&self.books, &self.duty, &self.duty.wash);
        let (oils, many) = (self.oils(), self.inside.kg_mol().len());
        let [gases @ .., gasoline, oil] = inputs else {
            return Err(ModelError::InvalidOperation);
        };
        let gases: Vec<_> = gases.iter().map(|s| s.inventory.clone()).collect();
        let gas = books.oils().moles(&StreamInventory::mix(layout, &gases)?)?;
        let gasoline = books.oils().moles(&gasoline.inventory)?;
        let oil = books.oils().moles(&oil.inventory)?;
        // Each stream brings what its inlet is there for, and the wash oil nothing that the plant itself would part.
        let strays = gas[many..]
            .iter()
            .chain(&gasoline[many..])
            .chain(&oil[..many]);
        let oil_kg = dot(&oil, oils.kg_mol());
        if strays.into_iter().any(|n| *n != 0.0) || oil_kg <= 0.0 {
            return Err(ModelError::InvalidOperation);
        }
        let plant = Plant {
            oils: &self.inside,
            gas_mol_s: &gas[..many],
            gasoline_mol_s: &gasoline[..many],
            gasoline_k: duty.gasoline_k,
            drum_k: duty.drum_k,
            drum_pa: duty.drum_pa,
            absorber: duty.absorber.clone(),
            desorber: duty.desorber,
            stabilizer: duty.stabilizer,
        };
        let part = wash.oil_kg_kg / oil_kg;
        let oil_mol_kg: Vec<f64> = oil.iter().map(|n| n * part).collect();
        let second = Wash {
            oils,
            oil_mol_kg: &oil_mol_kg,
            oil_k: wash.oil_k,
            stages: wash.stages,
            pascal: wash.pascal,
        };
        let (run, washed) = plant.run_washed(&second).map_err(refusal)?;
        let washes = dot(&run.gas, self.inside.kg_mol()) * wash.oil_kg_kg;
        let wash_oil = LimitUse::new(
            Origin::Physical,
            "wash-oil",
            "oil that washes a gas plant's gas, kg",
            washes,
            [0.0, oil_kg],
        )
        .check()?;

        // What leaves, in moles of every substance.
        let dry = washed.vapor[0].clone();
        let filled = |moles: &[f64]| {
            let mut all = moles.to_vec();
            all.resize(oil.len(), 0.0);
            all
        };
        let left: Vec<f64> = oil
            .iter()
            .zip(&dry)
            .map(|(n, up)| (n - up).max(0.0))
            .collect();
        let left = [vec![0.0; many], left[many..].to_vec()].concat();
        let leaves = [dry, filled(&run.lpg), filled(&run.gasoline), left];
        let states = [
            (washed.kelvin[0], wash.pascal, Side::Vapor),
            (
                run.stabilizer.kelvin[0],
                duty.stabilizer.pascal,
                Side::Liquid,
            ),
            (
                duty.absorber.returns_k,
                duty.stabilizer.pascal,
                Side::Liquid,
            ),
            (books.datum_k(), wash.pascal, Side::Liquid),
        ];

        let all = StreamInventory::mix(
            layout,
            &inputs
                .iter()
                .map(|s| s.inventory.clone())
                .collect::<Vec<_>>(),
        )?;
        let came = books.oils().moles(&all)?;
        let allowed = REMAINDER * came.iter().sum::<f64>();
        let mut rows: [Vec<_>; 4] = Default::default();
        for (ix, here) in books.oils().of() {
            let Some(amount) = all.rows().get(ix) else {
                continue;
            };
            let kg_mol = &oils.kg_mol()[here.clone()];
            let gap = |i: usize| leaves.iter().map(|m| m[i]).sum::<f64>() - came[i];
            if here.clone().map(gap).sum::<f64>().abs() > allowed {
                return Err(ModelError::NoConvergence);
            }
            // By weight. Molecules of one formula weigh the same.
            let parts = leaves.each_ref().map(|m| dot(&m[here.clone()], kg_mol));
            match *amount {
                MaterialAmount::Species { umol, carry_nmol } => {
                    let whole = Self::divide(umol, &parts);
                    for (i, (row, umol)) in rows.iter_mut().zip(whole).enumerate() {
                        let carry_nmol = if i == largest(&parts) { carry_nmol } else { 0 };
                        row.push((*ix, MaterialAmount::Species { umol, carry_nmol }));
                    }
                }
                MaterialAmount::Attributed { bulk_umol, ash_ug } => {
                    let each = bulk_umol.map(|umol| Self::divide(umol, &parts));
                    let ash = Self::divide(ash_ug, &parts);
                    for (i, row) in rows.iter_mut().enumerate() {
                        let amount = MaterialAmount::Attributed {
                            bulk_umol: each.map(|whole| whole[i]),
                            ash_ug: ash[i],
                        };
                        row.push((*ix, amount));
                    }
                }
            }
        }
        let mut heat = 0_i128;
        for stream in inputs {
            heat -= books.joules(stream)?;
        }
        let mut outlets = Vec::with_capacity(4);
        for ((row, moles), (kelvin, pascal, side)) in rows.into_iter().zip(&leaves).zip(states) {
            let phase = oils.phase(kelvin, pascal, moles, side)?;
            let joules = moles.iter().sum::<f64>() * phase.j_mol;
            let inventory = StreamInventory::new(layout, row, [])?;
            let outlet = books.stream(layout, inventory, moles, joules)?;
            heat += books.joules(&outlet)?;
            outlets.push(outlet);
        }
        let mut output = KernelOutput::transfer(outlets);
        output.heat_into_unit_j = i64::try_from(heat).map_err(|_| ModelError::Overflow)?;
        let towers = [&run.absorber, &run.desorber, &run.stabilizer, &washed];
        output.limits = tested(
            towers.iter().flat_map(|tower| &tower.kelvin).copied(),
            [duty.drum_pa, duty.stabilizer.pascal, wash.pascal],
        );
        output.limits.push(wash_oil);
        let part = washes / oil_kg;
        Ok(GasPlantRun {
            output,
            run,
            washed,
            oil_mol: oil.iter().map(|n| n * part).collect(),
        })
    }
}

fn largest(parts: &[f64; 4]) -> usize {
    let each = (0..parts.len()).max_by(|a, b| parts[*a].total_cmp(&parts[*b]));
    each.unwrap_or(0)
}

impl UnitKernel for GasPlantKernel<'_> {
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
