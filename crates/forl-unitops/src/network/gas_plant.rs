//! Characterized gas-plant fractionation on actual material and caloric ports.
//!
//! The native Fenske–Underwood–Gilliland model supplies exact apportioned
//! products. A total condenser returns liquid reflux with the distillate's
//! composition at the declared top state. Its gross cooling duty is
//! `(R + 1) * (H_vapor(D) - H_liquid(D))`, quantized once to joules. Reboiler
//! heat is that cooling duty plus the actual external port enthalpy increase.
//! Both services remain visible even when their signed net is zero.
//!
//! Relative volatilities and Underwood feed quality are declared shortcut
//! characterizations, not inferred equilibrium. Product temperatures must be
//! characterized boiling states for this total-condenser model. There is no
//! subcooler, partial condenser, noncondensable overhead, or internal heat
//! recovery here. Free traces must leave with bottoms; bound traces retain
//! their component's characterization. L1 identifies the model form, not a
//! qualification claim.

pub mod absorber;

use super::limits::LimitUse;
use super::{
    AtomicWeights, ComponentIx, ComponentLayout, Digest32, Encoder, EnergyCard,
    EnergyReferenceMismatch, FlowEnthalpyPort, InventoryError, KernelEvaluation, KernelOutput,
    KernelSpec, NetworkKernelError, ProcessHoldup, ProcessStream, Rung, SimTimeNs, StreamInventory,
    TraceAccount, UnitKernel, UnitUtilityDemand, bind_card, check_flow_inlets, check_inputs,
};
use crate::cdu::CutError;
use crate::fug::FugDesign;
use crate::gas_plant::column::{ColumnBinding, ColumnOperation, column_inventory};
use crate::gas_plant::{GasPlantError, MolarBasis, Outlet};
use forl_balance::ApportionmentError;
use forl_stream::SplitError;
use forl_thermo_bridge::EnthalpyError;
use forl_thermo_bridge::caloric::{CaloricError, CaloricEvaluation, CaloricPackage, CaloricPhase};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug)]
pub struct GasPlantState {
    pub temperature_k: f64,
    pub pressure_pa: f64,
}

/// Immutable material and property characterization. Every declared binding,
/// including unused rows, participates in the derived operating-card identity.
pub struct FractionatorModel<'a> {
    pub weights: &'a AtomicWeights,
    pub caloric: &'a CaloricPackage,
    pub bindings: BTreeMap<ComponentIx, ColumnBinding>,
    pub free_traces: BTreeMap<TraceAccount, Outlet>,
}

#[derive(Clone, Copy, Debug)]
pub struct FractionatorOperation {
    pub column: ColumnOperation,
    /// Saturated liquid distillate/reflux and saturated top vapor share this state.
    pub top: GasPlantState,
    /// Liquid bottoms state; all excluded nonvolatile stock leaves here.
    pub bottom: GasPlantState,
    /// Inclusive gross utility limits for this complete accounting interval, J.
    pub maximum_reboiler_j: u64,
    pub maximum_condenser_j: u64,
}

#[derive(Debug)]
pub struct FractionatorReport {
    pub design: Option<FugDesign>,
    pub inlet_enthalpy_j: i128,
    pub outlet_enthalpy_j: i128,
    pub required_heat_j: i64,
    pub distillate_liquid: CaloricEvaluation,
    pub distillate_vapor: CaloricEvaluation,
    pub bottoms_liquid: CaloricEvaluation,
    /// Floating property-model result before the one condenser-service rounding.
    pub condenser_unrounded_j: f64,
    /// Signed integer service minus the property-model result, J.
    pub condenser_rounding_residual_j: f64,
}

#[derive(Debug)]
pub struct FractionatorKernelRun {
    pub output: KernelOutput,
    pub utilities: UnitUtilityDemand,
    pub report: FractionatorReport,
}

#[derive(Debug)]
pub enum GasPlantKernelError {
    InvalidOperation,
    SourceCardKind,
    /// A segregated overhead phase cannot be represented by a total condenser.
    OverheadBypass(ComponentIx),
    /// A free-trace route alone does not characterize condensation/reflux.
    OverheadTrace(TraceAccount),
    NoActiveColumn,
    NonCondensingDistillate,
    ReboilerWouldCool {
        required_j: i128,
    },
    ReboilerCapacity {
        required_j: u64,
        maximum_j: u64,
    },
    CondenserCapacity {
        required_j: u64,
        maximum_j: u64,
    },
    Overflow,
    Reference(EnergyReferenceMismatch),
    Network(NetworkKernelError),
    Inventory(InventoryError),
    Caloric(CaloricError),
    Native(GasPlantError),
}

impl GasPlantKernelError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidOperation | Self::SourceCardKind => Some(902),
            Self::OverheadBypass(_)
            | Self::OverheadTrace(_)
            | Self::NoActiveColumn
            | Self::NonCondensingDistillate => Some(106),
            Self::ReboilerWouldCool { .. }
            | Self::ReboilerCapacity { .. }
            | Self::CondenserCapacity { .. } => Some(110),
            Self::Overflow
            | Self::Inventory(InventoryError::Overflow)
            | Self::Native(GasPlantError::Route(
                CutError::Inventory(InventoryError::Overflow)
                | CutError::Split(
                    SplitError::Apportionment(_)
                    | SplitError::Overflow
                    | SplitError::InvalidAllocation,
                ),
            )) => Some(102),
            Self::Reference(_) => Some(EnergyReferenceMismatch::CODE),
            Self::Network(error) => error.refusal_code(),
            Self::Caloric(error) => error.refusal_code(),
            Self::Native(error) => error.refusal_code(),
            _ => None,
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Reference(_)
            | Self::Caloric(
                CaloricError::Reference(_) | CaloricError::Enthalpy(EnthalpyError::Reference(_)),
            ) => Some(EnergyReferenceMismatch::SUBCASE),
            Self::Network(error) => error.subcase(),
            Self::Native(GasPlantError::Route(CutError::Split(SplitError::Apportionment(_)))) => {
                Some(ApportionmentError::SUBCASE)
            }
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Network(error) => error.raised_by(),
            Self::Reference(_) | Self::Inventory(_) => "forl-stream",
            Self::Native(GasPlantError::Route(CutError::Split(SplitError::Apportionment(_)))) => {
                ApportionmentError::RAISED_BY
            }
            Self::Native(
                GasPlantError::Inventory(_)
                | GasPlantError::Route(CutError::Inventory(_) | CutError::Split(_)),
            ) => "forl-stream",
            Self::Caloric(_) => "forl-thermo-bridge",
            _ => "forl-unitops",
        }
    }
}

impl std::fmt::Display for GasPlantKernelError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl std::error::Error for GasPlantKernelError {}

/// Nonreactive shortcut column with outlets in [distillate, bottoms] order.
/// Recycle evaluations have no hidden inventory or accumulated utility state.
pub struct FractionatorKernel<'a> {
    spec: KernelSpec,
    layout: Digest32,
    model: FractionatorModel<'a>,
    operation: FractionatorOperation,
}

impl<'a> FractionatorKernel<'a> {
    pub fn new(
        layout: &ComponentLayout,
        source: EnergyCard,
        inlet_count: usize,
        model: FractionatorModel<'a>,
        operation: FractionatorOperation,
    ) -> Result<Self, GasPlantKernelError> {
        use GasPlantKernelError as Error;
        let c = operation.column;
        if inlet_count == 0
            || !valid_state(operation.top)
            || !valid_state(operation.bottom)
            || !c.reflux_ratio.is_finite()
            || c.reflux_ratio < 0.0
            || !c.installed_theoretical_stages.is_finite()
            || c.installed_theoretical_stages < 0.0
            || c.recovery_denominator == 0
            || !c.keys.light_to_distillate.is_finite()
            || !c.keys.heavy_to_distillate.is_finite()
            || c.keys.heavy_to_distillate <= 0.0
            || c.keys.light_to_distillate >= 1.0
            || c.keys.light_to_distillate <= c.keys.heavy_to_distillate
            || !c.underwood.feed_liquid_fraction.is_finite()
            || !(0.0..=1.0).contains(&c.underwood.feed_liquid_fraction)
            || !c.underwood.root_tolerance.is_finite()
            || c.underwood.root_tolerance <= 0.0
            || c.underwood.root_tolerance >= 1.0
        {
            return Err(Error::InvalidOperation);
        }
        if source.unit_card().id.as_str().split(':').nth(1) != Some("gasplant") {
            return Err(Error::SourceCardKind);
        }
        if source.reference() != model.caloric.reference() {
            return Err(Error::Reference(EnergyReferenceMismatch {
                expected: source.reference(),
                actual: model.caloric.reference(),
            }));
        }
        let mut parameters = Encoder::new();
        parameters.field(layout.digest().as_bytes());
        parameters.field(model.weights.digest().as_bytes());
        parameters.field(&model.caloric.identity_bytes());
        parameters.field(
            &u64::try_from(inlet_count)
                .map_err(|_| Error::Overflow)?
                .to_le_bytes(),
        );
        parameters.field(&(model.bindings.len() as u64).to_le_bytes());
        for (&component, &binding) in &model.bindings {
            if layout
                .slots()
                .binary_search_by_key(&component, |slot| slot.0)
                .is_err()
            {
                return Err(Error::Inventory(InventoryError::UnknownComponent(
                    component,
                )));
            }
            parameters.field(&component.0.to_le_bytes());
            match binding {
                ColumnBinding::Volatile {
                    molar_basis,
                    relative_volatility,
                } => {
                    if !relative_volatility.is_finite() || relative_volatility <= 0.0 {
                        return Err(Error::InvalidOperation);
                    }
                    parameters.field(b"volatile");
                    encode_molar_basis(&mut parameters, molar_basis)?;
                    parameters.field(&relative_volatility.to_bits().to_le_bytes());
                }
                ColumnBinding::Bypass(Outlet::Bottoms) => parameters.field(b"bottoms-bypass"),
                ColumnBinding::Bypass(Outlet::Overhead) => {
                    return Err(Error::OverheadBypass(component));
                }
            }
        }
        for key in [c.keys.light_key, c.keys.heavy_key] {
            if !matches!(
                model.bindings.get(&key),
                Some(ColumnBinding::Volatile { .. })
            ) {
                return Err(Error::InvalidOperation);
            }
        }
        parameters.field(&(model.free_traces.len() as u64).to_le_bytes());
        for (&trace, &outlet) in &model.free_traces {
            if let TraceAccount::OrganicChlorine(component) = trace {
                return Err(Error::Native(GasPlantError::BoundTraceRoute(component)));
            }
            if outlet == Outlet::Overhead {
                return Err(Error::OverheadTrace(trace));
            }
            // Reuse the stream owner's canonical chemical identity encoding.
            let identity =
                StreamInventory::new(layout, [], [(trace, 1)]).map_err(Error::Inventory)?;
            parameters.field(identity.digest().as_bytes());
            parameters.field(&[match outlet {
                Outlet::Overhead => 0,
                Outlet::Bottoms => 1,
            }]);
        }
        parameters.field(&c.keys.light_key.0.to_le_bytes());
        parameters.field(&c.keys.heavy_key.0.to_le_bytes());
        for value in [
            c.keys.light_to_distillate,
            c.keys.heavy_to_distillate,
            c.reflux_ratio,
            c.installed_theoretical_stages,
            c.underwood.feed_liquid_fraction,
            c.underwood.root_tolerance,
            operation.top.temperature_k,
            operation.top.pressure_pa,
            operation.bottom.temperature_k,
            operation.bottom.pressure_pa,
        ] {
            parameters.field(&value.to_bits().to_le_bytes());
        }
        parameters.field(&[c.underwood.iteration_budget]);
        parameters.field(&c.recovery_denominator.to_le_bytes());
        parameters.field(&operation.maximum_reboiler_j.to_le_bytes());
        parameters.field(&operation.maximum_condenser_j.to_le_bytes());
        let spec = KernelSpec {
            card: bind_card(
                &source,
                "forl.network.gas-plant.fractionator.provisional.v1",
                &parameters.into_bytes(),
            )
            .map_err(Error::Network)?,
            rung: Rung::L1,
            inlet_count,
            outlet_count: 2,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate().map_err(Error::Network)?;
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
    ) -> Result<FractionatorKernelRun, GasPlantKernelError> {
        use GasPlantKernelError as Error;
        if layout.digest() != self.layout {
            return Err(Error::Inventory(InventoryError::LayoutMismatch));
        }
        check_inputs(&self.spec, layout, inputs, opening_holdup).map_err(Error::Network)?;
        let reference = self.spec.card.reference();
        check_flow_inlets(layout, inputs, reference).map_err(Error::Network)?;
        let mut inlet_enthalpy_j = 0i128;
        for stream in inputs {
            inlet_enthalpy_j = inlet_enthalpy_j
                .checked_add(i128::from(
                    stream
                        .flow_enthalpy_on(reference)
                        .map_err(Error::Reference)?,
                ))
                .ok_or(Error::Overflow)?;
        }
        let stocks: Vec<_> = inputs
            .iter()
            .map(|stream| stream.inventory.clone())
            .collect();
        let feed = StreamInventory::mix(layout, &stocks).map_err(Error::Inventory)?;
        let empty = feed.rows().is_empty() && feed.traces().is_empty();
        let products = column_inventory(
            layout,
            self.model.weights,
            &feed,
            &self.model.bindings,
            &self.model.free_traces,
            self.operation.column,
        )
        .map_err(Error::Native)?;
        if !empty && products.design.is_none() {
            return Err(Error::NoActiveColumn);
        }
        let evaluate = |stock: &StreamInventory, state: GasPlantState, phase| {
            self.model
                .caloric
                .evaluate(
                    layout,
                    stock,
                    self.model.weights,
                    state.temperature_k,
                    state.pressure_pa,
                    phase,
                )
                .map_err(Error::Caloric)
        };
        let distillate_liquid = evaluate(
            &products.distillate,
            self.operation.top,
            CaloricPhase::Liquid,
        )?;
        let distillate_vapor = evaluate(
            &products.distillate,
            self.operation.top,
            CaloricPhase::Vapor,
        )?;
        let bottoms_liquid = evaluate(
            &products.bottoms,
            self.operation.bottom,
            CaloricPhase::Liquid,
        )?;
        let outlet_enthalpy_j = i128::from(
            distillate_liquid
                .enthalpy
                .flow_enthalpy_on(reference)
                .map_err(Error::Reference)?,
        ) + i128::from(
            bottoms_liquid
                .enthalpy
                .flow_enthalpy_on(reference)
                .map_err(Error::Reference)?,
        );
        let required_heat_j = i64::try_from(
            outlet_enthalpy_j
                .checked_sub(inlet_enthalpy_j)
                .ok_or(Error::Overflow)?,
        )
        .map_err(|_| Error::Overflow)?;
        let latent_j = distillate_vapor.unrounded_j - distillate_liquid.unrounded_j;
        if !empty && (!latent_j.is_finite() || latent_j <= 0.0) {
            return Err(Error::NonCondensingDistillate);
        }
        let condenser_unrounded_j = (self.operation.column.reflux_ratio + 1.0) * latent_j;
        let condenser_j = rounded_service(condenser_unrounded_j)?;
        let reboiler_wide_j = i128::from(required_heat_j) + i128::from(condenser_j);
        if reboiler_wide_j < 0 {
            return Err(Error::ReboilerWouldCool {
                required_j: reboiler_wide_j,
            });
        }
        let reboiler_j = u64::try_from(reboiler_wide_j).map_err(|_| Error::Overflow)?;
        if condenser_j > self.operation.maximum_condenser_j {
            return Err(Error::CondenserCapacity {
                required_j: condenser_j,
                maximum_j: self.operation.maximum_condenser_j,
            });
        }
        if reboiler_j > self.operation.maximum_reboiler_j {
            return Err(Error::ReboilerCapacity {
                required_j: reboiler_j,
                maximum_j: self.operation.maximum_reboiler_j,
            });
        }
        let mut output = KernelOutput::transfer(vec![
            ProcessStream {
                inventory: products.distillate,
                enthalpy: distillate_liquid.enthalpy,
            },
            ProcessStream {
                inventory: products.bottoms,
                enthalpy: bottoms_liquid.enthalpy,
            },
        ]);
        output.heat_into_unit_j = required_heat_j;
        let most = self.operation;
        output.limits = [
            (
                "condenser-duty",
                "heat out of the condenser (J)",
                condenser_j,
                most.maximum_condenser_j,
            ),
            (
                "reboiler-duty",
                "heat into the reboiler (J)",
                reboiler_j,
                most.maximum_reboiler_j,
            ),
        ]
        .map(|(name, what, joules, most)| LimitUse::at_most(name, what, joules as f64, most as f64))
        .into();
        output.apportionment_receipts = products.receipts;
        let utilities = UnitUtilityDemand {
            heating_j: reboiler_j,
            cooling_j: condenser_j,
            shaft_work_input_j: 0,
            shaft_work_output_j: 0,
        };
        Ok(FractionatorKernelRun {
            output,
            utilities,
            report: FractionatorReport {
                design: products.design,
                inlet_enthalpy_j,
                outlet_enthalpy_j,
                required_heat_j,
                distillate_liquid,
                distillate_vapor,
                bottoms_liquid,
                condenser_unrounded_j,
                condenser_rounding_residual_j: condenser_j as f64 - condenser_unrounded_j,
            },
        })
    }
}

impl UnitKernel for FractionatorKernel<'_> {
    type Error = GasPlantKernelError;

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

    fn evaluate_with_utilities(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<KernelEvaluation, Self::Error> {
        self.evaluate_with_report(layout, inputs, opening_holdup)
            .map(|run| KernelEvaluation {
                output: run.output,
                utilities: run.utilities,
            })
    }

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

fn valid_state(state: GasPlantState) -> bool {
    state.temperature_k.is_finite()
        && state.temperature_k > 0.0
        && state.pressure_pa.is_finite()
        && state.pressure_pa > 0.0
}

fn encode_molar_basis(
    parameters: &mut Encoder,
    basis: MolarBasis,
) -> Result<(), GasPlantKernelError> {
    match basis {
        MolarBasis::Defined => parameters.field(b"defined"),
        MolarBasis::Attributed {
            molar_mass_fg_per_nmol,
        } => {
            if molar_mass_fg_per_nmol == 0 {
                return Err(GasPlantKernelError::InvalidOperation);
            }
            parameters.field(b"attributed");
            parameters.field(&molar_mass_fg_per_nmol.to_le_bytes());
        }
    }
    Ok(())
}

fn rounded_service(value: f64) -> Result<u64, GasPlantKernelError> {
    let rounded = value.round_ties_even();
    // u64::MAX rounds upward to 2^64 in binary64: the upper endpoint is exclusive.
    if rounded.is_finite() && (0.0..18_446_744_073_709_551_616.0).contains(&rounded) {
        Ok(rounded as u64)
    } else {
        Err(GasPlantKernelError::Overflow)
    }
}
