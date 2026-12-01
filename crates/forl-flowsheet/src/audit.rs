//! Shared audit projections; material and energy roles stay positionally aligned.
use crate::network::{
    AtomicWeights, ComponentLayout, FlowEnthalpyPort, KernelOutput, ProcessHoldup, ProcessStream,
    SimTimeNs, StoredEnergyPort, StreamInventory, UnitId, UnitKernel,
};
use forl_balance::{
    closure::StepMaterials,
    energy::EnergyStep,
    guard::ScheduledStep,
    unit_step::{UnitStep, UnitStepError, UnitStepReceipt, audit_unit_step},
};

pub(crate) struct Materials {
    inlets: Vec<StreamInventory>,
    outlets: Vec<StreamInventory>,
    opening: Vec<StreamInventory>,
    closing: Vec<StreamInventory>,
    sinks: Vec<StreamInventory>,
}

impl Materials {
    pub(crate) fn new(
        inputs: &[ProcessStream],
        opening: &[ProcessHoldup],
        output: &KernelOutput,
    ) -> Self {
        Self {
            inlets: inputs.iter().map(|p| p.inventory.clone()).collect(),
            outlets: output.outlets.iter().map(|p| p.inventory.clone()).collect(),
            opening: opening.iter().map(|p| p.inventory.clone()).collect(),
            closing: output
                .closing_holdup
                .iter()
                .map(|p| p.inventory.clone())
                .collect(),
            sinks: output.sinks.iter().map(|p| p.inventory.clone()).collect(),
        }
    }

    fn step(&self) -> StepMaterials<'_> {
        StepMaterials {
            inflows: &self.inlets,
            outflows: &self.outlets,
            holdup_before: &self.opening,
            holdup_after: &self.closing,
            sinks: &self.sinks,
        }
    }
}

pub(crate) struct EnergyViews<'a> {
    inlets: Vec<&'a dyn FlowEnthalpyPort>,
    outlets: Vec<&'a dyn FlowEnthalpyPort>,
    opening: Vec<&'a dyn StoredEnergyPort>,
    closing: Vec<&'a dyn StoredEnergyPort>,
    sinks: Vec<&'a dyn FlowEnthalpyPort>,
    heat: i64,
    work: i64,
}

impl<'a> EnergyViews<'a> {
    pub(crate) fn new(
        inputs: &'a [ProcessStream],
        opening: &'a [ProcessHoldup],
        output: &'a KernelOutput,
    ) -> Self {
        Self {
            inlets: inputs
                .iter()
                .map(|p| &p.enthalpy as &dyn FlowEnthalpyPort)
                .collect(),
            outlets: output
                .outlets
                .iter()
                .map(|p| &p.enthalpy as &dyn FlowEnthalpyPort)
                .collect(),
            opening: opening
                .iter()
                .map(|p| &p.energy as &dyn StoredEnergyPort)
                .collect(),
            closing: output
                .closing_holdup
                .iter()
                .map(|p| &p.energy as &dyn StoredEnergyPort)
                .collect(),
            sinks: output
                .sinks
                .iter()
                .map(|p| &p.enthalpy as &dyn FlowEnthalpyPort)
                .collect(),
            heat: output.heat_into_unit_j,
            work: output.shaft_work_by_unit_j,
        }
    }

    pub(crate) fn step(&self) -> EnergyStep<'_> {
        EnergyStep {
            inlets: &self.inlets,
            outlets: &self.outlets,
            opening_holdup: &self.opening,
            closing_holdup: &self.closing,
            sinks: &self.sinks,
            heat_into_unit_j: self.heat,
            shaft_work_by_unit_j: self.work,
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn audit<E>(
    id: &UnitId,
    step: SimTimeNs,
    layout: &ComponentLayout,
    weights: &AtomicWeights,
    kernel: &dyn UnitKernel<Error = E>,
    inputs: &[ProcessStream],
    opening: &[ProcessHoldup],
    output: &KernelOutput,
) -> Result<UnitStepReceipt, UnitStepError> {
    let materials = Materials::new(inputs, opening, output);
    let energy = EnergyViews::new(inputs, opening, output);
    audit_unit_step(UnitStep {
        key: &ScheduledStep {
            unit: id.clone(),
            step,
        },
        rung: kernel.spec().rung,
        card: &kernel.spec().card,
        layout,
        weights,
        materials: materials.step(),
        model: kernel.molecular_model(output),
        energy: energy.step(),
    })
}
