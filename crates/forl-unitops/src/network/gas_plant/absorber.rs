//! Kremser light-end recovery on actual gas and initially solute-free lean oil.
//!
//! Inlets are [wet gas, lean liquid]; outlets are [residue vapor, rich liquid].
//! The native constant-molar-flow shortcut uses the actual interval's L/V.
//! Both products use the declared contact T/P and common caloric reference.
//! Solvent evaporation, loaded-lean desorption and heats of mixing require
//! other characterized models and are not inferred by this adapter.

use super::{GasPlantKernelError, GasPlantState, encode_molar_basis, valid_state};
use crate::gas_plant::{
    AbsorberBinding, AbsorberOperation as ContactOperation, AbsorberRecovery, GasPlantError,
    MolarBasis, Outlet, absorb_inventory, check_gas_capacity,
};
use crate::network::{
    AtomicWeights, ComponentIx, ComponentLayout, Digest32, Encoder, EnergyCard,
    EnergyReferenceMismatch, FlowEnthalpyPort, InventoryError, KernelEvaluation, KernelOutput,
    KernelSpec, ProcessHoldup, ProcessStream, Rung, SimTimeNs, StreamInventory, TraceAccount,
    UnitKernel, bind_card, check_flow_inlets, check_inputs,
};
use forl_thermo_bridge::caloric::{CaloricEvaluation, CaloricPackage, CaloricPhase};
use std::collections::BTreeMap;

pub struct AbsorberModel<'a> {
    pub weights: &'a AtomicWeights,
    pub caloric: &'a CaloricPackage,
    /// K=y/x is the characterized equilibrium ratio at the contact state.
    pub gas_bindings: BTreeMap<ComponentIx, AbsorberBinding>,
    pub lean_bindings: BTreeMap<ComponentIx, MolarBasis>,
    pub gas_traces: BTreeMap<TraceAccount, Outlet>,
}

#[derive(Clone, Copy, Debug)]
pub struct AbsorberOperation {
    pub contact: ContactOperation,
    pub state: GasPlantState,
    /// Inclusive signed heat into this complete interval's unit boundary, J.
    pub heat_duty_j: [i64; 2],
    /// Limit on native characterized gas-component moles; free trace accounts
    /// are conserved but have no gas molar characterization in this shortcut.
    /// A rate constraint requires explicit interval endpoints on every call.
    /// None means no gas-handling limit has been supplied, not infinite capacity.
    pub maximum_gas_mol_per_second: Option<f64>,
}

#[derive(Debug)]
pub struct AbsorberReport {
    pub contact_active: bool,
    pub gas_amount_nmol: u128,
    pub lean_amount_nmol: u128,
    pub recoveries: Vec<AbsorberRecovery>,
    pub elapsed_ns: Option<i128>,
    pub actual_gas_mol_per_second: Option<f64>,
    pub inlet_enthalpy_j: i128,
    pub outlet_enthalpy_j: i128,
    pub required_heat_j: i64,
    pub residue_caloric: CaloricEvaluation,
    pub rich_caloric: CaloricEvaluation,
}

#[derive(Debug)]
pub struct AbsorberKernelRun {
    pub output: KernelOutput,
    pub report: AbsorberReport,
}

#[derive(Debug)]
pub enum AbsorberKernelError {
    MissingInterval,
    InvalidInterval {
        start: SimTimeNs,
        end: SimTimeNs,
    },
    DutyOutsideRange {
        required_j: i64,
        allowed_j: [i64; 2],
    },
    Physical(GasPlantKernelError),
}

impl AbsorberKernelError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::MissingInterval | Self::InvalidInterval { .. } => Some(902),
            Self::DutyOutsideRange { .. } => Some(110),
            Self::Physical(error) => error.refusal_code(),
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Physical(error) => error.subcase(),
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Physical(error) => error.raised_by(),
            _ => "forl-unitops",
        }
    }
}

impl From<GasPlantKernelError> for AbsorberKernelError {
    fn from(error: GasPlantKernelError) -> Self {
        Self::Physical(error)
    }
}

impl std::fmt::Display for AbsorberKernelError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl std::error::Error for AbsorberKernelError {}

pub struct AbsorberKernel<'a> {
    spec: KernelSpec,
    layout: Digest32,
    model: AbsorberModel<'a>,
    operation: AbsorberOperation,
}

impl<'a> AbsorberKernel<'a> {
    pub fn new(
        layout: &ComponentLayout,
        source: EnergyCard,
        model: AbsorberModel<'a>,
        operation: AbsorberOperation,
    ) -> Result<Self, AbsorberKernelError> {
        use GasPlantKernelError as Physical;
        if !valid_state(operation.state)
            || operation.heat_duty_j[0] > operation.heat_duty_j[1]
            || operation.contact.recovery_denominator == 0
            || operation
                .maximum_gas_mol_per_second
                .is_some_and(|limit| !limit.is_finite() || limit < 0.0)
        {
            return Err(Physical::InvalidOperation.into());
        }
        if source.unit_card().id.as_str().split(':').nth(1) != Some("gasplant") {
            return Err(Physical::SourceCardKind.into());
        }
        if source.reference() != model.caloric.reference() {
            return Err(Physical::Reference(EnergyReferenceMismatch {
                expected: source.reference(),
                actual: model.caloric.reference(),
            })
            .into());
        }
        let mut parameters = Encoder::new();
        parameters.field(layout.digest().as_bytes());
        parameters.field(model.weights.digest().as_bytes());
        parameters.field(&model.caloric.identity_bytes());
        let component = |ix: ComponentIx| -> Result<(), Physical> {
            if layout
                .slots()
                .binary_search_by_key(&ix, |row| row.0)
                .is_err()
            {
                Err(Physical::Inventory(InventoryError::UnknownComponent(ix)))
            } else {
                Ok(())
            }
        };
        parameters.field(&(model.gas_bindings.len() as u64).to_le_bytes());
        for (&ix, binding) in &model.gas_bindings {
            component(ix)?;
            if !binding.equilibrium_k.is_finite() || binding.equilibrium_k < 0.0 {
                return Err(Physical::InvalidOperation.into());
            }
            parameters.field(&ix.0.to_le_bytes());
            encode_molar_basis(&mut parameters, binding.molar_basis)?;
            parameters.field(&binding.equilibrium_k.to_bits().to_le_bytes());
        }
        parameters.field(&(model.lean_bindings.len() as u64).to_le_bytes());
        for (&ix, &basis) in &model.lean_bindings {
            component(ix)?;
            parameters.field(&ix.0.to_le_bytes());
            encode_molar_basis(&mut parameters, basis)?;
        }
        parameters.field(&(model.gas_traces.len() as u64).to_le_bytes());
        for (&trace, &outlet) in &model.gas_traces {
            if let TraceAccount::OrganicChlorine(ix) = trace {
                return Err(Physical::Native(GasPlantError::BoundTraceRoute(ix)).into());
            }
            let identity =
                StreamInventory::new(layout, [], [(trace, 1)]).map_err(Physical::Inventory)?;
            parameters.field(identity.digest().as_bytes());
            parameters.field(&[match outlet {
                Outlet::Overhead => 0,
                Outlet::Bottoms => 1,
            }]);
        }
        parameters.field(&operation.contact.theoretical_stages.to_le_bytes());
        parameters.field(&operation.contact.recovery_denominator.to_le_bytes());
        parameters.field(&operation.state.temperature_k.to_bits().to_le_bytes());
        parameters.field(&operation.state.pressure_pa.to_bits().to_le_bytes());
        for bound in operation.heat_duty_j {
            parameters.field(&bound.to_le_bytes());
        }
        match operation.maximum_gas_mol_per_second {
            None => parameters.field(b"unconstrained-gas-rate"),
            Some(limit) => {
                parameters.field(b"bounded-gas-rate");
                parameters.field(&limit.to_bits().to_le_bytes());
            }
        }
        let spec = KernelSpec {
            card: bind_card(
                &source,
                "forl.network.gas-plant.absorber.provisional.v1",
                &parameters.into_bytes(),
            )
            .map_err(Physical::Network)?,
            rung: Rung::L1,
            inlet_count: 2,
            outlet_count: 2,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate().map_err(Physical::Network)?;
        Ok(Self {
            spec,
            layout: layout.digest(),
            model,
            operation,
        })
    }

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<AbsorberKernelRun, AbsorberKernelError> {
        if self.operation.maximum_gas_mol_per_second.is_some() {
            return Err(AbsorberKernelError::MissingInterval);
        }
        self.run(layout, inputs, opening_holdup, None)
    }

    pub fn evaluate_interval_with_report(
        &self,
        start: SimTimeNs,
        end: SimTimeNs,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<AbsorberKernelRun, AbsorberKernelError> {
        if end <= start {
            return Err(AbsorberKernelError::InvalidInterval { start, end });
        }
        // Widen before subtraction, including endpoints spanning the entire clock domain.
        let elapsed_ns = i128::from(end.0) - i128::from(start.0);
        self.run(layout, inputs, opening_holdup, Some(elapsed_ns))
    }

    fn run(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
        elapsed_ns: Option<i128>,
    ) -> Result<AbsorberKernelRun, AbsorberKernelError> {
        use GasPlantKernelError as Physical;
        if layout.digest() != self.layout {
            return Err(Physical::Inventory(InventoryError::LayoutMismatch).into());
        }
        check_inputs(&self.spec, layout, inputs, opening_holdup).map_err(Physical::Network)?;
        let reference = self.spec.card.reference();
        check_flow_inlets(layout, inputs, reference).map_err(Physical::Network)?;
        let mut inlet_enthalpy_j = 0i128;
        for input in inputs {
            inlet_enthalpy_j = inlet_enthalpy_j
                .checked_add(i128::from(
                    input
                        .flow_enthalpy_on(reference)
                        .map_err(Physical::Reference)?,
                ))
                .ok_or(Physical::Overflow)?;
        }
        let products = absorb_inventory(
            layout,
            self.model.weights,
            &inputs[0].inventory,
            &inputs[1].inventory,
            &self.model.gas_bindings,
            &self.model.lean_bindings,
            &self.model.gas_traces,
            self.operation.contact,
        )
        .map_err(Physical::Native)?;
        let actual_gas_mol_per_second = elapsed_ns
            .map(|elapsed| {
                check_gas_capacity(
                    products.gas_amount_nmol,
                    elapsed as f64 / 1_000_000_000.0,
                    self.operation
                        .maximum_gas_mol_per_second
                        .unwrap_or(f64::MAX),
                )
                .map_err(Physical::Native)
            })
            .transpose()?;
        let evaluate = |stock: &StreamInventory, phase| {
            self.model
                .caloric
                .evaluate(
                    layout,
                    stock,
                    self.model.weights,
                    self.operation.state.temperature_k,
                    self.operation.state.pressure_pa,
                    phase,
                )
                .map_err(Physical::Caloric)
        };
        let residue_caloric = evaluate(&products.residue_gas, CaloricPhase::Vapor)?;
        let rich_caloric = evaluate(&products.rich_liquid, CaloricPhase::Liquid)?;
        let outlet_enthalpy_j = i128::from(
            residue_caloric
                .enthalpy
                .flow_enthalpy_on(reference)
                .map_err(Physical::Reference)?,
        ) + i128::from(
            rich_caloric
                .enthalpy
                .flow_enthalpy_on(reference)
                .map_err(Physical::Reference)?,
        );
        let required_heat_j = i64::try_from(
            outlet_enthalpy_j
                .checked_sub(inlet_enthalpy_j)
                .ok_or(Physical::Overflow)?,
        )
        .map_err(|_| Physical::Overflow)?;
        if !(self.operation.heat_duty_j[0]..=self.operation.heat_duty_j[1])
            .contains(&required_heat_j)
        {
            return Err(AbsorberKernelError::DutyOutsideRange {
                required_j: required_heat_j,
                allowed_j: self.operation.heat_duty_j,
            });
        }
        let mut output = KernelOutput::transfer(vec![
            ProcessStream {
                inventory: products.residue_gas,
                enthalpy: residue_caloric.enthalpy.clone(),
            },
            ProcessStream {
                inventory: products.rich_liquid,
                enthalpy: rich_caloric.enthalpy.clone(),
            },
        ]);
        output.heat_into_unit_j = required_heat_j;
        output.apportionment_receipts = products.receipts;
        Ok(AbsorberKernelRun {
            output,
            report: AbsorberReport {
                contact_active: products.contact_active,
                gas_amount_nmol: products.gas_amount_nmol,
                lean_amount_nmol: products.lean_amount_nmol,
                recoveries: products.recoveries,
                elapsed_ns,
                actual_gas_mol_per_second,
                inlet_enthalpy_j,
                outlet_enthalpy_j,
                required_heat_j,
                residue_caloric,
                rich_caloric,
            },
        })
    }
}

impl UnitKernel for AbsorberKernel<'_> {
    type Error = AbsorberKernelError;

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
        self.evaluate_interval_with_report(start, end, layout, inputs, opening_holdup)
            .map(|run| run.output)
    }

    fn evaluate_interval_with_utilities(
        &self,
        start: SimTimeNs,
        end: SimTimeNs,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<KernelEvaluation, Self::Error> {
        self.evaluate_interval(start, end, layout, inputs, opening_holdup)
            .map(KernelEvaluation::from_output)
    }
}
