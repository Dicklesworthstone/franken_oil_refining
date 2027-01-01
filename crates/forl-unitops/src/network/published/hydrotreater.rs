//! A diesel hydrotreater: a fired heater and the adiabatic bed of [`crate::hydrotreater::bed`].
//!
//! Ports are [oil, gas] → [effluent]. The heater brings both to the bed's inlet temperature, and that is the unit's heat. The
//! bed itself exchanges none: its outlet temperature is the one at which the effluent holds what went in. The slope at which
//! the bed warms with the sulfur removed is therefore not set on a thermometer. It follows from the enthalpies of the
//! caloric package.
//!
//! The rate law knows neither the gas nor its purity (`tests/plant_hydrotreater.rs` states what that costs), so the kernel
//! refuses a gas flow or a purity away from those at which the rate was set. The oil counts as liquid and the gas as gas at
//! both ends of the bed; nothing boils or dissolves. What comes with the oil and does not react, such as the last of a naphtha, counts
//! in the oil's volume but passes as a gas, and the sulfur is counted by the weight of the rest.

use super::{ModelError, check_interval, put};
use crate::hydrotreater::{
    HydrotreaterCard, HydrotreaterComponent, HydrotreaterConditions, HydrotreaterProducts,
};
use crate::network::limits::{LimitUse, Origin, check_all};
use crate::network::{
    AtomicWeights, ComponentIx, ComponentLayout, Encoder, EnergyCard, EnergyReferenceMismatch,
    FlowEnthalpyPort, KernelOutput, KernelSpec, MaterialAmount, MolecularModel, ProcessHoldup,
    ProcessStream, Rung, SimDurationNs, SimTimeNs, StreamInventory, UnitKernel, bind_card,
    check_flow_inlets, check_inputs,
};
use forl_thermo_bridge::caloric::{CaloricPackage, CaloricPhase};

/// Cubic meters of one mole of an ideal gas at 0 °C and 1 atm.
pub const NORMAL_M3_MOL: f64 = 8.314_462_618 * 273.15 / 101_325.0; // numbers: exact

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BedOperation {
    pub inlet_k: f64,
    /// Of the whole gas. The rate law's range must be one of total pressure too.
    pub pressure_pa: f64,
    /// Filled with catalyst, m³.
    pub bed_m3: f64,
    /// Turns the oil's mass into the volume that the space velocity counts.
    pub oil_kg_m3: f64,
    pub activity: f64,
    /// Gas at 0 °C and 1 atm over oil, m³/m³.
    pub gas_to_oil: [f64; 2],
    /// Mole fraction of hydrogen in the gas.
    pub hydrogen_share: [f64; 2],
    pub steps: u32,
    /// The length of the accounting interval, which turns its amounts into flows.
    pub interval: SimDurationNs,
}

#[derive(Debug)]
pub struct BedRun {
    pub output: KernelOutput,
    pub products: HydrotreaterProducts,
    pub lhsv_per_hour: f64,
    pub gas_to_oil: f64,
    pub outlet_k: f64,
    /// Kelvins by which the bed would warm if all sulfur were removed.
    pub warming_k: f64,
}

pub struct HydrotreaterBedKernel<'a> {
    spec: KernelSpec,
    reactor: HydrotreaterCard,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
    operation: BedOperation,
}

impl<'a> HydrotreaterBedKernel<'a> {
    pub fn new(
        layout: &ComponentLayout,
        source: EnergyCard,
        reactor: HydrotreaterCard,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        operation: BedOperation,
    ) -> Result<Self, ModelError> {
        let o = operation;
        let positive = [o.inlet_k, o.pressure_pa, o.bed_m3, o.oil_kg_m3, o.activity]
            .into_iter()
            .all(|value| value.is_finite() && value > 0.0);
        let ranges = [o.gas_to_oil, o.hydrogen_share]
            .into_iter()
            .all(|[low, high]| low >= 0.0 && low <= high && high.is_finite());
        if !positive || !ranges || o.activity > 1.0 || o.steps == 0 || o.interval.0 <= 0 {
            return Err(ModelError::InvalidOperation);
        }
        if source.reference() != caloric.reference() {
            return Err(ModelError::Reference(EnergyReferenceMismatch {
                expected: source.reference(),
                actual: caloric.reference(),
            }));
        }
        let mut parameters = Encoder::new();
        parameters.field(reactor.configuration_digest().as_bytes());
        parameters.field(weights.digest().as_bytes());
        parameters.field(&caloric.identity_bytes());
        put(
            &mut parameters,
            [
                o.inlet_k,
                o.pressure_pa,
                o.bed_m3,
                o.oil_kg_m3,
                o.activity,
                o.gas_to_oil[0],
                o.gas_to_oil[1],
                o.hydrogen_share[0],
                o.hydrogen_share[1],
            ],
        );
        parameters.field(&o.steps.to_le_bytes());
        parameters.field(&o.interval.0.to_le_bytes());
        let card = bind_card(
            &source,
            "forl.network.hydrotreater-bed-card.provisional.v1",
            &parameters.into_bytes(),
        )?;
        let reactor = reactor.rebind(layout, card.unit_card().clone())?;
        let spec = KernelSpec {
            card,
            rung: Rung::L1,
            inlet_count: 2,
            outlet_count: 1,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate()?;
        Ok(Self {
            spec,
            reactor,
            weights,
            caloric,
            operation,
        })
    }

    fn is_oil(&self, ix: ComponentIx) -> bool {
        self.reactor.components().get(&ix) == Some(&HydrotreaterComponent::Oil)
    }

    /// Kilograms that come with the oil, and moles of gas and of hydrogen in it.
    fn feeds(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
    ) -> Result<[f64; 3], ModelError> {
        for stream in inputs {
            if stream.inventory.traces().values().any(|&n| n != 0) {
                return Err(ModelError::TraceInventory);
            }
        }
        let [oil, gas] = [&inputs[0].inventory, &inputs[1].inventory];
        let known = self.reactor.components();
        if let Some(&ix) = oil.rows().keys().find(|ix| !known.contains_key(ix)) {
            return Err(ModelError::UncharacterizedComponent(ix));
        }
        let kilograms: i128 = oil.cut_masses_fg(layout, self.weights)?.values().sum();
        let roles = self.reactor.stoichiometry();
        let (mut moles, mut hydrogen) = (0.0, 0.0);
        for (&ix, amount) in gas.rows() {
            let known = ix == roles.hydrogen
                || ix == roles.hydrogen_sulfide
                || self.reactor.components().contains_key(&ix);
            let &MaterialAmount::Species { umol, carry_nmol } = amount else {
                return Err(ModelError::UncharacterizedComponent(ix));
            };
            if !known {
                return Err(ModelError::UncharacterizedComponent(ix));
            }
            let found = umol as f64 / 1e6 + f64::from(carry_nmol) / 1e9; // numbers: exact
            moles += found;
            if ix == roles.hydrogen {
                hydrogen = found;
            }
        }
        Ok([kilograms as f64 / 1e18, moles, hydrogen]) // numbers: exact
    }

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<BedRun, ModelError> {
        let o = self.operation;
        check_inputs(&self.spec, layout, inputs, opening_holdup)?;
        let reference = self.spec.card.reference();
        check_flow_inlets(layout, inputs, reference)?;
        let [oil_kg, gas_mol, hydrogen_mol] = self.feeds(layout, inputs)?;
        let hours = o.interval.0 as f64 / 3.6e12; // numbers: exact
        let oil_m3 = oil_kg / o.oil_kg_m3;
        let lhsv_per_hour = oil_m3 / hours / o.bed_m3;
        let gas_to_oil = gas_mol * NORMAL_M3_MOL / oil_m3;
        let law = self.reactor.kinetics().domain();
        let mut limits = check_all([
            LimitUse::of_model(
                "gas-over-oil",
                "gas over oil (Nm3/m3)",
                gas_to_oil,
                o.gas_to_oil,
            ),
            LimitUse::of_model(
                "hydrogen-share",
                "hydrogen in the gas",
                hydrogen_mol / gas_mol,
                o.hydrogen_share,
            ),
            // The law refuses this too, but does not say which of its limits it was.
            LimitUse::of_model(
                "space-velocity",
                "oil over catalyst (1/h)",
                lhsv_per_hour,
                law.lhsv_per_hour,
            ),
        ])?;

        let feed = StreamInventory::mix(
            layout,
            &[inputs[0].inventory.clone(), inputs[1].inventory.clone()],
        )?;
        let phase = |ix: Option<ComponentIx>| {
            if ix.is_some_and(|ix| self.is_oil(ix)) {
                CaloricPhase::Liquid
            } else {
                CaloricPhase::Vapor
            }
        };
        let warmed = self.caloric.evaluate_mixed(
            layout,
            &feed,
            self.weights,
            o.inlet_k,
            o.pressure_pa,
            phase,
        )?;
        let enthalpy = warmed.enthalpy;
        let held = enthalpy.flow_enthalpy_on(reference)?;
        let inlet = HydrotreaterConditions {
            temperature_k: o.inlet_k,
            hydrogen_partial_pressure_pa: o.pressure_pa,
            lhsv_per_hour,
            activity: o.activity,
        };
        let [_, hottest] = law.temperature_k;

        // The warming decides how much sulfur leaves, and that decides the warming. The heat of a mole of sulfur hardly
        // depends on how many have gone, so a few rounds settle it.
        let mut warming_k = 0.0;
        for _ in 0..20 {
            let products =
                self.reactor
                    .run_bed(layout, &feed, self.weights, inlet, warming_k, o.steps)?;
            // The heat before it is rounded to the ledger's joules: a joule more or less would move the sulfur removed, and
            // with it the hydrogen that comes back, against the hydrogen that came. A recycle can go round for ever on that.
            // The range ends a little past the law's, so that the law is the one to refuse.
            let outlet_k = self.caloric.temperature(
                layout,
                &products.effluent,
                self.weights,
                warmed.unrounded_j,
                o.pressure_pa,
                [o.inlet_k - 5.0, hottest + 50.0], // numbers: solver
                phase,
            )?;
            let removed = products.achieved_removed_fraction;
            let found = if removed > 0.0 {
                (outlet_k - o.inlet_k) / removed
            } else {
                0.0
            };
            // numbers: solver
            if (found - warming_k).abs() > 1e-8 {
                warming_k = found;
                continue;
            }
            let mut came = 0_i128;
            for stream in inputs {
                came += i128::from(stream.flow_enthalpy_on(reference)?);
            }
            let mut output = KernelOutput::transfer(vec![ProcessStream {
                inventory: products.effluent.clone(),
                enthalpy,
            }]);
            output.heat_into_unit_j =
                i64::try_from(i128::from(held) - came).map_err(|_| ModelError::Overflow)?;
            output.apportionment_receipts = products.receipts.clone();
            output.reaction_extents = products
                .extents
                .iter()
                .map(|extent| (extent.component.0, extent.sulfur_removed))
                .collect();
            limits.extend(LimitUse::nearest(
                Origin::ModelAssumption,
                "bed-temperature",
                "oil in the bed (K)",
                [o.inlet_k, outlet_k],
                law.temperature_k,
            ));
            limits.extend([
                LimitUse::of_model(
                    "bed-pressure",
                    "gas in the bed (Pa)",
                    o.pressure_pa,
                    law.hydrogen_partial_pressure_pa,
                ),
                LimitUse::of_model(
                    "feed-sulfur",
                    "sulfur in the oil (ppmw)",
                    products.kinetics.inlet_sulfur_ppmw,
                    law.inlet_sulfur_ppmw,
                ),
            ]);
            output.limits = limits;
            return Ok(BedRun {
                output,
                products,
                lhsv_per_hour,
                gas_to_oil,
                outlet_k,
                warming_k,
            });
        }
        Err(ModelError::NoConvergence)
    }
}

impl UnitKernel for HydrotreaterBedKernel<'_> {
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

    fn molecular_model<'a>(&'a self, output: &'a KernelOutput) -> MolecularModel<'a> {
        MolecularModel::AttributedReactions {
            card: self.reactor.reactions(),
            extents: &output.reaction_extents,
        }
    }
}
