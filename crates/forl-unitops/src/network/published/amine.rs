//! An amine absorber and its regenerator: [`crate::amine::contactor`] and [`crate::amine::stripper`] in a network.
//!
//! - [`AbsorberKernel`]: [sour gas, lean solvent] → [treated gas, rich solvent]. No heat enters. The column's temperatures
//!   follow from its inlets' enthalpies, and the rich solvent takes what the treated gas leaves.
//! - [`RegeneratorKernel`]: [rich solvent] → [lean solvent, acid gas]. The exchanger between lean and rich solvent, the
//!   reboiler, the condenser and the cooler of the lean solvent all lie inside. Reboiler heat and cooling are reported apart.
//!
//! A loaded solution's enthalpy is that of the unloaded solution, plus that of the gases it holds, less the heat they gave
//! off as they dissolved ([`Equilibrium::heat_j_mol`](crate::amine::equilibrium::Equilibrium)). The gases and the water
//! count from the network's reference. The amine counts from zero at 303.2 K, which no balance notices, because no amine
//! leaves the circuit.
//!
//! Water and amine stay in the solvent: the gases leave dry. The columns' own balances leave out the sensible heat of the
//! gas that dissolves. The ledger does not, so [`AbsorberRun::rich_gap_k`] states how far the two rich temperatures part.

use super::{ModelError, check_interval, put, within};
use crate::amine::contactor::{Absorption, Contactor, LeanSolvent, SourGas};
use crate::amine::equilibrium::{Amine, Loading, Solvent, WATER_KG_MOL};
use crate::amine::material::partition;
use crate::amine::stripper::{Regeneration, RichSolvent, Stripper};
use crate::network::{
    AtomicWeights, ComponentIx, ComponentLayout, Encoder, EnergyCard, EnergyReferenceMismatch,
    FlowEnthalpyPort, FormationEnthalpy, KernelEvaluation, KernelOutput, KernelSpec,
    MaterialAmount, ProcessHoldup, ProcessStream, ResidualEnthalpy, Rung, SensibleEnthalpy,
    SimDurationNs, SimTimeNs, StreamInventory, TotalEnthalpy, UnitKernel, UnitUtilityDemand,
    bind_card, check_flow_inlets, check_inputs,
};
use forl_balance::closure::StreamReactionError;
use forl_thermo_bridge::caloric::{CaloricPackage, CaloricPhase};
use forl_thermo_bridge::records::{STANDARD_K, liquid_water};
use forl_thermo_bridge::water::Saturation;
use std::collections::BTreeMap;

/// Where a solution and a sour gas can be: from the start of hydrogen sulfide's heat record to the hottest of the
/// equilibrium's fitted points.
// numbers: published (forl_thermo_bridge::records; tests/fixtures/plant/amine_solubility.tsv)
const RANGE_K: [f64; 2] = [300.0, 409.0];

/// The solvent, and the layout's names for it and for the acid gases.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AmineSystem {
    pub kind: Amine,
    /// Heat-stable salts, moles per mole of amine.
    pub bound_acid: f64,
    pub amine: ComponentIx,
    pub water: ComponentIx,
    pub hydrogen_sulfide: ComponentIx,
    pub carbon_dioxide: ComponentIx,
}

/// A solution read off a stream.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Solution {
    pub solvent: Solvent,
    pub loading: Loading,
    pub amine_mol: f64,
    /// Without the dissolved gases.
    pub unloaded_kg: f64,
}

/// What both columns need to read a solution and to price its enthalpy.
struct Circuit<'a> {
    system: AmineSystem,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
    pressure_pa: f64,
    /// Added to a kilogram of water's enthalpy to bring it onto the network's reference.
    water_datum_j_kg: f64,
}

fn moles(inventory: &StreamInventory, ix: ComponentIx) -> f64 {
    match inventory.rows().get(&ix) {
        Some(&MaterialAmount::Species { umol, carry_nmol }) => {
            umol as f64 / 1e6 + f64::from(carry_nmol) / 1e9 // numbers: exact
        }
        _ => 0.0,
    }
}

/// Whole micromoles as nanomoles, and never more than there are.
fn transfer(moles: f64, held: f64) -> u64 {
    // numbers: exact
    let whole = |mol: f64| (mol.max(0.0) * 1e6) as u64;
    // numbers: exact (half a micromole)
    whole(moles + 5e-7).min(whole(held)) * 1000
}

impl<'a> Circuit<'a> {
    fn new(
        layout: &ComponentLayout,
        source: &EnergyCard,
        system: AmineSystem,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        pressure_pa: f64,
    ) -> Result<Self, ModelError> {
        if source.reference() != caloric.reference() {
            return Err(ModelError::Reference(EnergyReferenceMismatch {
                expected: source.reference(),
                actual: caloric.reference(),
            }));
        }
        for (ix, atoms) in [
            (system.amine, system.kind.atoms()),
            (system.water, &[(1, 2), (8, 1)]),
            (system.hydrogen_sulfide, &[(1, 2), (16, 1)]),
            (system.carbon_dioxide, &[(6, 1), (8, 2)]),
        ] {
            let bound = layout
                .bind_species(ix)
                .map_err(|error| StreamReactionError::Reaction(error.into()))?;
            if bound.atoms.as_ref() != atoms {
                return Err(ModelError::WrongFormula(ix));
            }
        }
        let formed = liquid_water().enthalpy(STANDARD_K)? / WATER_KG_MOL;
        Ok(Self {
            system,
            weights,
            caloric,
            pressure_pa,
            water_datum_j_kg: formed - Saturation::at_temperature(STANDARD_K)?.liquid_j_kg,
        })
    }

    fn identity(&self, record: &mut Encoder) {
        let s = &self.system;
        record.field(match s.kind {
            Amine::Diethanolamine => b"DEA",
            Amine::Methyldiethanolamine => b"MDEA",
            Amine::Monoethanolamine => b"MEA",
        });
        for ix in [s.amine, s.water, s.hydrogen_sulfide, s.carbon_dioxide] {
            record.field(&ix.0.to_le_bytes());
        }
        put(record, [s.bound_acid, self.pressure_pa]);
        record.field(self.weights.digest().as_bytes());
        record.field(&self.caloric.identity_bytes());
    }

    fn solution(&self, inventory: &StreamInventory) -> Result<Solution, ModelError> {
        let s = &self.system;
        if inventory.traces().values().any(|&n| n != 0) {
            return Err(ModelError::TraceInventory);
        }
        let known = [s.amine, s.water, s.hydrogen_sulfide, s.carbon_dioxide];
        if let Some(&ix) = inventory.rows().keys().find(|ix| !known.contains(ix)) {
            return Err(ModelError::UncharacterizedComponent(ix));
        }
        let [amine_mol, water, h2s, co2] = known.map(|ix| moles(inventory, ix));
        let amine_kg = amine_mol * s.kind.kg_mol();
        let unloaded_kg = amine_kg + water * WATER_KG_MOL;
        within("amine (mol)", amine_mol, [f64::MIN_POSITIVE, f64::MAX])?;
        Ok(Solution {
            solvent: Solvent {
                amine: s.kind,
                mass_fraction: amine_kg / unloaded_kg,
                bound_acid: s.bound_acid,
            },
            loading: Loading {
                h2s: h2s / amine_mol,
                co2: co2 / amine_mol,
            },
            amine_mol,
            unloaded_kg,
        })
    }

    /// Joules of a solution, on the network's reference.
    fn joules(
        &self,
        layout: &ComponentLayout,
        inventory: &StreamInventory,
        kelvin: f64,
    ) -> Result<f64, ModelError> {
        let found = self.solution(inventory)?;
        let Solution {
            solvent, loading, ..
        } = found;
        let s = &self.system;
        let gases = StreamInventory::new(
            layout,
            [s.hydrogen_sulfide, s.carbon_dioxide]
                .into_iter()
                .filter_map(|ix| inventory.rows().get(&ix).map(|&amount| (ix, amount))),
            [],
        )?;
        let gases_j = self
            .caloric
            .evaluate(
                layout,
                &gases,
                self.weights,
                kelvin,
                self.pressure_pa,
                CaloricPhase::Vapor,
            )?
            .unrounded_j;
        let water = (1.0 - solvent.mass_fraction) * self.water_datum_j_kg;
        let unloaded = found.unloaded_kg * (solvent.enthalpy_j_kg(kelvin)? + water);
        let given_off = found.amine_mol * solvent.equilibrium(kelvin, loading)?.heat_j_mol;
        Ok(unloaded + gases_j - given_off)
    }

    /// The temperature at which a solution holds this much.
    fn kelvin(
        &self,
        layout: &ComponentLayout,
        inventory: &StreamInventory,
        joules: f64,
    ) -> Result<f64, ModelError> {
        let [mut low, mut high] = RANGE_K;
        let excess = |kelvin| -> Result<f64, ModelError> {
            Ok(self.joules(layout, inventory, kelvin)? - joules)
        };
        let mut ends: [f64; 2] = [excess(low)?, excess(high)?];
        if ends[0] > 0.0 || ends[1] < 0.0 {
            let away = if ends[0] > 0.0 { low } else { high };
            return Err(ModelError::OutsideRange {
                variable: "solution temperature (K), beyond",
                value: away,
                supported: RANGE_K,
            });
        }
        // The enthalpy is almost a line, so the chord's root is close, and the Illinois rule keeps both ends moving.
        let mut side = 0;
        for _ in 0..100 {
            let next = (low * ends[1] - high * ends[0]) / (ends[1] - ends[0]);
            let found = excess(next)?;
            // numbers: solver
            if found == 0.0 || high - low < 1e-9 || found.abs() < 1e-11 * joules.abs() {
                return Ok(next);
            }
            let above = found > 0.0;
            let now = if above { 1 } else { -1 };
            if above {
                (high, ends[1]) = (next, found);
            } else {
                (low, ends[0]) = (next, found);
            }
            if side == now {
                ends[usize::from(!above)] *= 0.5; // numbers: solver
            }
            side = now;
        }
        Err(ModelError::NoConvergence)
    }

    fn total(&self, joules: i64) -> Result<TotalEnthalpy, ModelError> {
        let reference = self.caloric.reference();
        // A solution's enthalpy is one number here. The ledger wants three terms and only their sum matters to it.
        Ok(TotalEnthalpy::compose(
            FormationEnthalpy::on_reference(reference, joules),
            SensibleEnthalpy::on_reference(reference, 0),
            ResidualEnthalpy::on_reference(reference, 0),
            reference,
        )?)
    }

    /// The enthalpy of a solvent stream, for a feed or for the first guess of the lean solvent.
    fn stream(
        &self,
        layout: &ComponentLayout,
        inventory: StreamInventory,
        kelvin: f64,
    ) -> Result<ProcessStream, ModelError> {
        let joules = whole(self.joules(layout, &inventory, kelvin)?)?;
        Ok(ProcessStream {
            inventory,
            enthalpy: self.total(joules)?,
        })
    }
}

fn whole(joules: f64) -> Result<i64, ModelError> {
    // numbers: exact (below 2^63)
    if joules.is_finite() && joules.abs() < 9.2e18 {
        Ok(joules.round_ties_even() as i64)
    } else {
        Err(ModelError::Overflow)
    }
}

/// Moves whole micromoles of the two acid gases out of a stream. The first answer keeps the rest.
fn split(
    layout: &ComponentLayout,
    from: &StreamInventory,
    system: &AmineSystem,
    moved: [f64; 2],
) -> Result<
    (
        StreamInventory,
        StreamInventory,
        Vec<crate::network::ApportionmentReceipt>,
    ),
    ModelError,
> {
    let gases = [system.hydrogen_sulfide, system.carbon_dioxide];
    let amounts: BTreeMap<_, _> = gases
        .into_iter()
        .zip(moved)
        .map(|(ix, moved)| (ix, transfer(moved, moles(from, ix))))
        .collect();
    Ok(partition(layout, from, &amounts)?)
}

/// The absorber's size, and how it is run.
#[derive(Clone, Debug, PartialEq)]
pub struct AbsorberOperation {
    pub contactor: Contactor,
    /// Equal columns side by side.
    pub trains: f64,
    pub pressure_pa: f64,
    pub interval: SimDurationNs,
}

#[derive(Debug)]
pub struct AbsorberRun {
    pub output: KernelOutput,
    pub gas: SourGas,
    pub lean: LeanSolvent,
    pub absorption: Absorption,
    /// The rich solvent's temperature on the ledger less the column's own, K.
    pub rich_gap_k: f64,
}

pub struct AbsorberKernel<'a> {
    spec: KernelSpec,
    circuit: Circuit<'a>,
    operation: AbsorberOperation,
}

impl<'a> AbsorberKernel<'a> {
    pub fn new(
        layout: &ComponentLayout,
        source: EnergyCard,
        system: AmineSystem,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        operation: AbsorberOperation,
    ) -> Result<Self, ModelError> {
        let o = &operation;
        if !(o.trains.is_finite() && o.trains > 0.0 && o.interval.0 > 0) {
            return Err(ModelError::InvalidOperation);
        }
        let circuit = Circuit::new(layout, &source, system, weights, caloric, o.pressure_pa)?;
        let mut parameters = Encoder::new();
        circuit.identity(&mut parameters);
        put(&mut parameters, [o.trains, o.contactor.co2_rate_m3_mol_s]);
        for stage in &o.contactor.stages {
            put(&mut parameters, [stage.lean_share, stage.liquid_m3]);
        }
        parameters.field(&o.interval.0.to_le_bytes());
        let spec = KernelSpec {
            card: bind_card(
                &source,
                "forl.network.amine-absorber-card.provisional.v1",
                &parameters.into_bytes(),
            )?,
            rung: Rung::L1,
            inlet_count: 2,
            outlet_count: 2,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate()?;
        Ok(Self {
            spec,
            circuit,
            operation,
        })
    }

    /// A solvent stream at this temperature, for a feed or for the first guess of the lean solvent.
    pub fn solvent_stream(
        &self,
        layout: &ComponentLayout,
        inventory: StreamInventory,
        kelvin: f64,
    ) -> Result<ProcessStream, ModelError> {
        self.circuit.stream(layout, inventory, kelvin)
    }

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<AbsorberRun, ModelError> {
        check_inputs(&self.spec, layout, inputs, opening_holdup)?;
        let reference = self.spec.card.reference();
        check_flow_inlets(layout, inputs, reference)?;
        let (o, circuit, s) = (&self.operation, &self.circuit, &self.circuit.system);
        let [sour, lean] = [&inputs[0], &inputs[1]];
        let gas_j = sour.flow_enthalpy_on(reference)?;
        let lean_j = lean.flow_enthalpy_on(reference)?;

        if sour.inventory.traces().values().any(|&n| n != 0) {
            return Err(ModelError::TraceInventory);
        }
        let mut gas_mol = 0.0;
        for (&ix, amount) in sour.inventory.rows() {
            if ix == s.amine || !matches!(amount, MaterialAmount::Species { .. }) {
                return Err(ModelError::UncharacterizedComponent(ix));
            }
            gas_mol += moles(&sour.inventory, ix);
        }
        let brought = [s.hydrogen_sulfide, s.carbon_dioxide].map(|ix| moles(&sour.inventory, ix));
        let gas_k = circuit.caloric.temperature(
            layout,
            &sour.inventory,
            circuit.weights,
            gas_j as f64,
            o.pressure_pa,
            RANGE_K,
            |_| CaloricPhase::Vapor,
        )?;
        let vapor = |inventory: &StreamInventory, kelvin| {
            circuit.caloric.evaluate(
                layout,
                inventory,
                circuit.weights,
                kelvin,
                o.pressure_pa,
                CaloricPhase::Vapor,
            )
        };
        let capacity = vapor(&sour.inventory, gas_k)?.heat_capacity_j_per_k;
        let solution = circuit.solution(&lean.inventory)?;
        let lean_k = circuit.kelvin(layout, &lean.inventory, lean_j as f64)?;

        // Amounts of the interval to flows in one column.
        let per_second = 1.0 / (o.interval.0 as f64 / 1e9 * o.trains); // numbers: exact
        let gas = SourGas {
            mol_s: gas_mol * per_second,
            h2s: brought[0] / gas_mol,
            co2: brought[1] / gas_mol,
            temperature_k: gas_k,
            pressure_pa: o.pressure_pa,
            heat_capacity_j_mol_k: capacity / gas_mol,
        };
        let lean_solvent = LeanSolvent {
            solvent: solution.solvent,
            loading: solution.loading,
            temperature_k: lean_k,
            kg_s: solution.unloaded_kg * per_second,
        };
        let stages = o.contactor.absorb_by_stage(&gas, &lean_solvent)?;
        let absorption = Absorption::of(&stages);

        let carrier = gas_mol - brought[0] - brought[1];
        let passed = carrier / (1.0 - absorption.h2s - absorption.co2);
        let taken = [
            brought[0] - passed * absorption.h2s,
            brought[1] - passed * absorption.co2,
        ];
        // A gas cleaner than the lean solvent would strip it. The column can do that, this ledger's one-way transfer cannot.
        for taken in taken {
            let share = taken / solution.amine_mol;
            within("acid gas taken up per amine", share, [-1e-9, 1.0])?; // numbers: solver
        }
        let (treated, caught, receipts) = split(layout, &sour.inventory, s, taken)?;
        let rich = StreamInventory::mix(layout, &[lean.inventory.clone(), caught])?;
        let treated_enthalpy = vapor(&treated, absorption.gas_out_k)?.enthalpy;
        let rich_j = i128::from(gas_j) + i128::from(lean_j)
            - i128::from(treated_enthalpy.flow_enthalpy_on(reference)?);
        let rich_j = i64::try_from(rich_j).map_err(|_| ModelError::Overflow)?;
        let rich_gap_k = circuit.kelvin(layout, &rich, rich_j as f64)? - absorption.rich_k;
        let mut output = KernelOutput::transfer(vec![
            ProcessStream {
                inventory: treated,
                enthalpy: treated_enthalpy,
            },
            ProcessStream {
                inventory: rich,
                enthalpy: circuit.total(rich_j)?,
            },
        ]);
        output.apportionment_receipts = receipts;
        output.limits = solution.solvent.limits(
            stages.iter().map(|stage| stage.kelvin).chain([lean_k]),
            stages.iter().map(|stage| stage.loading),
        );
        Ok(AbsorberRun {
            output,
            gas,
            lean: lean_solvent,
            absorption,
            rich_gap_k,
        })
    }
}

impl UnitKernel for AbsorberKernel<'_> {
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

    fn evaluate_interval(
        &self,
        start: SimTimeNs,
        end: SimTimeNs,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<KernelOutput, Self::Error> {
        check_interval(self.operation.interval, start, end)?;
        self.evaluate(layout, inputs, opening_holdup)
    }
}

/// The regenerator, and how it is run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RegeneratorOperation {
    pub stripper: Stripper,
    /// Into the reboiler, J per kg of unloaded solution.
    pub heat_j_kg: f64,
    /// The rich solvent after the exchanger with the lean.
    pub feed_k: f64,
    /// The lean solvent after its cooler.
    pub lean_k: f64,
}

#[derive(Debug)]
pub struct RegeneratorRun {
    pub evaluation: KernelEvaluation,
    pub rich: Solution,
    pub regeneration: Regeneration,
}

pub struct RegeneratorKernel<'a> {
    spec: KernelSpec,
    circuit: Circuit<'a>,
    operation: RegeneratorOperation,
}

impl<'a> RegeneratorKernel<'a> {
    pub fn new(
        layout: &ComponentLayout,
        source: EnergyCard,
        system: AmineSystem,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        operation: RegeneratorOperation,
    ) -> Result<Self, ModelError> {
        let o = &operation;
        let circuit = Circuit::new(layout, &source, system, weights, caloric, o.stripper.top_pa)?;
        let mut parameters = Encoder::new();
        circuit.identity(&mut parameters);
        parameters.field(&(o.stripper.stages as u64).to_le_bytes());
        put(
            &mut parameters,
            [
                o.stripper.co2_efficiency,
                o.stripper.reboiler_pa,
                o.stripper.top_pa,
                o.stripper.condenser_k,
                o.heat_j_kg,
                o.feed_k,
                o.lean_k,
            ],
        );
        let spec = KernelSpec {
            card: bind_card(
                &source,
                "forl.network.amine-regenerator-card.provisional.v1",
                &parameters.into_bytes(),
            )?,
            rung: Rung::L1,
            inlet_count: 1,
            outlet_count: 2,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate()?;
        Ok(Self {
            spec,
            circuit,
            operation,
        })
    }

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<RegeneratorRun, ModelError> {
        check_inputs(&self.spec, layout, inputs, opening_holdup)?;
        let reference = self.spec.card.reference();
        check_flow_inlets(layout, inputs, reference)?;
        let (o, circuit) = (&self.operation, &self.circuit);
        let rich = circuit.solution(&inputs[0].inventory)?;
        let regeneration = o.stripper.regenerate(
            &RichSolvent {
                solvent: rich.solvent,
                loading: rich.loading,
                temperature_k: o.feed_k,
            },
            o.heat_j_kg,
        )?;
        let driven_off = [
            rich.loading.h2s - regeneration.lean.h2s,
            rich.loading.co2 - regeneration.lean.co2,
        ]
        .map(|share| share * rich.amine_mol);
        let (lean, acid, receipts) =
            split(layout, &inputs[0].inventory, &circuit.system, driven_off)?;
        let lean = circuit.stream(layout, lean, o.lean_k)?;
        let acid = ProcessStream {
            enthalpy: circuit
                .caloric
                .evaluate(
                    layout,
                    &acid,
                    circuit.weights,
                    o.stripper.condenser_k,
                    o.stripper.top_pa,
                    CaloricPhase::Vapor,
                )?
                .enthalpy,
            inventory: acid,
        };
        let net = i128::from(lean.flow_enthalpy_on(reference)?)
            + i128::from(acid.flow_enthalpy_on(reference)?)
            - i128::from(inputs[0].flow_enthalpy_on(reference)?);
        let reboiler = whole(o.heat_j_kg * rich.unloaded_kg)?;
        let removed = i128::from(reboiler) - net;
        let mut output = KernelOutput::transfer(vec![lean, acid]);
        output.heat_into_unit_j = i64::try_from(net).map_err(|_| ModelError::Overflow)?;
        output.apportionment_receipts = receipts;
        output.limits = rich.solvent.limits(
            [
                o.feed_k,
                regeneration.top_k,
                regeneration.reboiler_k,
                o.lean_k,
            ],
            [rich.loading, regeneration.lean],
        );
        let utilities = UnitUtilityDemand {
            heating_j: u64::try_from(reboiler).map_err(|_| ModelError::Overflow)?,
            // Negative when the reboiler gives less than the products carry off. Such a column would need no cooling water.
            cooling_j: u64::try_from(removed).map_err(|_| ModelError::OutsideRange {
                variable: "cooling of the regenerator (J)",
                value: removed as f64,
                supported: [0.0, f64::MAX],
            })?,
            ..UnitUtilityDemand::default()
        };
        Ok(RegeneratorRun {
            evaluation: KernelEvaluation { output, utilities },
            rich,
            regeneration,
        })
    }
}

impl UnitKernel for RegeneratorKernel<'_> {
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
            .map(|run| run.evaluation.output)
    }

    fn evaluate_with_utilities(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<KernelEvaluation, Self::Error> {
        self.evaluate_with_report(layout, inputs, opening_holdup)
            .map(|run| run.evaluation)
    }

    /// Everything here is per amount of solvent, so any interval will do.
    fn evaluate_interval_with_utilities(
        &self,
        _start: SimTimeNs,
        _end: SimTimeNs,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<KernelEvaluation, Self::Error> {
        self.evaluate_with_utilities(layout, inputs, opening_holdup)
    }
}
