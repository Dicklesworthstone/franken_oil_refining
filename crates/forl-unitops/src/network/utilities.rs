//! Fuel-header allocation and combustion with explicit physical energy ports.
//!
//! The header routes two real inventories into delivered fuel, primary surplus
//! and unused makeup. It partitions each inlet's existing total enthalpy on the
//! native nonselective split; the heating-value demand is never added as heat.
//! Combustion consumes a real fuel and oxidant inlet, replays admitted molecular
//! reactions, and derives signed duty from characterized exhaust enthalpy.
//! Supplied cards are provisional physical models, not permit qualification.

use super::limits::LimitUse;
use super::{
    ApportionmentReceipt, AtomicWeights, ComponentIx, ComponentLayout, Digest32, Encoder,
    EnergyCard, EnergyReferenceMismatch, FlowEnthalpyPort, KernelOutput, KernelSpec,
    MolecularModel, NetworkKernelError, ProcessHoldup, ProcessStream, Rung, StreamInventory,
    TotalEnthalpy, UnitKernel, bind_card, check_flow_inlets, check_inputs,
};
use crate::combustion::{CombustionCard, CombustionError, CombustionProducts};
use crate::fuel_gas::{
    FuelDrawReport, FuelEnergy, FuelGasCard, FuelGasError, FuelGasProducts, HeatingValueConvention,
};
use forl_balance::IntegerApportioner;
use forl_basis::{ExactApportioner, RecipientWeight};
use forl_thermo_bridge::EnthalpyError;
use forl_thermo_bridge::caloric::{CaloricError, CaloricPackage, CaloricPhase};

/// Prescribed exhaust state and inclusive signed heat allowance for one interval.
/// Negative heat is heat released from combustion to an external consumer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CombustionOperation {
    pub temperature_k: f64,
    pub pressure_pa: f64,
    pub heat_duty_j: [i64; 2],
}

#[derive(Debug, PartialEq)]
pub enum UtilitiesKernelError {
    InvalidOperation,
    SourceCardMismatch,
    DutyOutsideRange {
        required_j: i64,
        allowed_j: [i64; 2],
    },
    Overflow,
    Reference(EnergyReferenceMismatch),
    Network(NetworkKernelError),
    FuelGas(FuelGasError),
    Combustion(CombustionError),
    Caloric(CaloricError),
}

impl UtilitiesKernelError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidOperation | Self::SourceCardMismatch => Some(902),
            Self::DutyOutsideRange { .. } => Some(106),
            Self::Overflow => Some(102),
            Self::Reference(_) => Some(924),
            Self::Network(error) => error.refusal_code(),
            Self::FuelGas(error) => error.refusal_code(),
            Self::Combustion(error) => error.refusal_code(),
            Self::Caloric(error) => error.refusal_code(),
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Reference(_)
            | Self::Caloric(CaloricError::Reference(_))
            | Self::Caloric(CaloricError::Enthalpy(EnthalpyError::Reference(_))) => {
                Some(EnergyReferenceMismatch::SUBCASE)
            }
            Self::Network(error) => error.subcase(),
            Self::FuelGas(error) => error.subcase(),
            Self::Combustion(error) => error.subcase(),
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Reference(_) => "forl-stream",
            Self::Network(error) => error.raised_by(),
            Self::FuelGas(error) => error.raised_by(),
            Self::Combustion(error) => error.raised_by(),
            Self::Caloric(_) => "forl-thermo-bridge",
            _ => "forl-unitops",
        }
    }
}

impl std::fmt::Display for UtilitiesKernelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for UtilitiesKernelError {}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// Shares follow the exact native material split. Whole-micromole rounding can
/// leave a physical child empty at a nonzero grid fraction; an empty child must
/// carry zero extensive energy. All other fractions remain unchanged.
fn partition_supply(
    card: &EnergyCard,
    feed: &ProcessStream,
    report: &FuelDrawReport,
    inlet_index: u32,
) -> Result<([TotalEnthalpy; 2], ApportionmentReceipt), UtilitiesKernelError> {
    use UtilitiesKernelError::*;
    let mut parts = if report.drawn_nmol == 0 {
        [0, 1]
    } else if report.drawn_nmol == report.available_nmol {
        [1, 0]
    } else {
        [
            report.selected_parts,
            report.denominator - report.selected_parts,
        ]
    };
    let divisor = gcd(parts[0], parts[1]);
    for part in &mut parts {
        *part /= divisor;
    }
    let recipients = [
        RecipientWeight {
            component: ComponentIx(0),
            weight: parts[0],
        },
        RecipientWeight {
            component: ComponentIx(1),
            weight: parts[1],
        },
    ];
    let mut column = Encoder::new();
    column.field(&card.unit_card().encode());
    column.field(feed.inventory.digest().as_bytes());
    column.field(card.reference().0.as_bytes());
    column.field(&inlet_index.to_le_bytes());
    column.field(&report.selected_parts.to_le_bytes());
    column.field(&report.denominator.to_le_bytes());
    column.field(&report.available_nmol.to_le_bytes());
    column.field(&report.drawn_nmol.to_le_bytes());
    let split = IntegerApportioner
        .apportion(
            Digest32::of(
                "forl.network.fuel-gas-enthalpy.provisional.v1",
                &column.into_bytes(),
            ),
            i128::from(feed.flow_enthalpy_on(card.reference()).map_err(Reference)?),
            &recipients,
        )
        .map_err(|error| Network(NetworkKernelError::Apportionment(error)))?;
    let shares = [
        i64::try_from(split.amounts[0]).map_err(|_| Overflow)?,
        i64::try_from(split.amounts[1]).map_err(|_| Overflow)?,
    ];
    let enthalpies = feed
        .enthalpy
        .partition(&shares)
        .map_err(|error| Network(NetworkKernelError::EnthalpyPartition(error)))?;
    Ok(([enthalpies[0], enthalpies[1]], split.receipt))
}

#[derive(Debug)]
pub struct FuelGasKernelRun {
    pub output: KernelOutput,
    pub products: FuelGasProducts,
}

pub struct FuelGasKernel {
    spec: KernelSpec,
    header: FuelGasCard,
    demand: FuelEnergy,
}

impl FuelGasKernel {
    /// Inlets: 0 primary supply, 1 actual makeup inventory.
    /// Outlets: 0 served fuel, 1 primary surplus, 2 unused makeup.
    pub fn new(
        layout: &ComponentLayout,
        source: EnergyCard,
        header: FuelGasCard,
        demand: FuelEnergy,
    ) -> Result<Self, UtilitiesKernelError> {
        use UtilitiesKernelError::*;
        if layout.digest() != header.layout_digest() {
            return Err(FuelGas(FuelGasError::LayoutMismatch));
        }
        if source.reference() != header.reference() {
            return Err(Reference(EnergyReferenceMismatch {
                expected: source.reference(),
                actual: header.reference(),
            }));
        }
        header.validate_demand(demand).map_err(FuelGas)?;
        let mut parameters = Encoder::new();
        parameters.field(header.configuration_digest().as_bytes());
        parameters.field(demand.reference.0.as_bytes());
        parameters.field(&[match demand.convention {
            HeatingValueConvention::Lower => 0,
            HeatingValueConvention::Higher => 1,
        }]);
        parameters.field(&demand.nanojoules.to_le_bytes());
        let spec = KernelSpec {
            card: bind_card(
                &source,
                "forl.network.fuel-gas-card.provisional.v1",
                &parameters.into_bytes(),
            )
            .map_err(Network)?,
            rung: Rung::L1,
            inlet_count: 2,
            outlet_count: 3,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate().map_err(Network)?;
        Ok(Self {
            spec,
            header,
            demand,
        })
    }

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<FuelGasKernelRun, UtilitiesKernelError> {
        use UtilitiesKernelError::*;
        check_inputs(&self.spec, layout, inputs, opening_holdup).map_err(Network)?;
        check_flow_inlets(layout, inputs, self.spec.card.reference()).map_err(Network)?;
        let products = self
            .header
            .run(
                layout,
                &inputs[0].inventory,
                &inputs[1].inventory,
                self.demand,
            )
            .map_err(FuelGas)?;
        let (primary, primary_receipt) =
            partition_supply(&self.spec.card, &inputs[0], &products.report.primary, 0)?;
        let (makeup, makeup_receipt) =
            partition_supply(&self.spec.card, &inputs[1], &products.report.makeup, 1)?;
        let delivered = TotalEnthalpy::sum(self.spec.card.reference(), &[primary[0], makeup[0]])
            .map_err(|error| Network(NetworkKernelError::Enthalpy(error)))?;
        let mut output = KernelOutput::transfer(vec![
            ProcessStream {
                inventory: products.served_fuel.clone(),
                enthalpy: delivered,
            },
            ProcessStream {
                inventory: products.primary_surplus.clone(),
                enthalpy: primary[1],
            },
            ProcessStream {
                inventory: products.unused_makeup.clone(),
                enthalpy: makeup[1],
            },
        ]);
        output.apportionment_receipts = products.receipts.clone();
        output
            .apportionment_receipts
            .extend([primary_receipt, makeup_receipt]);
        Ok(FuelGasKernelRun { output, products })
    }
}

impl UnitKernel for FuelGasKernel {
    type Error = UtilitiesKernelError;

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

#[derive(Debug)]
pub struct CombustionKernelRun {
    pub output: KernelOutput,
    pub products: CombustionProducts,
}

pub struct CombustionKernel<'a> {
    spec: KernelSpec,
    reactor: CombustionCard,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
    operation: CombustionOperation,
}

impl<'a> CombustionKernel<'a> {
    /// Inlets are actual fuel (0) and oxidant (1), both counted in the material
    /// and energy ledger. Outlet 0 is the complete vapor exhaust, including
    /// excess oxygen, diluent and any fuel left by target or oxygen limits.
    pub fn new(
        layout: &ComponentLayout,
        source: EnergyCard,
        reactor: CombustionCard,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        operation: CombustionOperation,
    ) -> Result<Self, UtilitiesKernelError> {
        use UtilitiesKernelError::*;
        if source.unit_card() != reactor.reactions().card() {
            return Err(SourceCardMismatch);
        }
        if source.reference() != caloric.reference() {
            return Err(Reference(EnergyReferenceMismatch {
                expected: source.reference(),
                actual: caloric.reference(),
            }));
        }
        if ![operation.temperature_k, operation.pressure_pa]
            .into_iter()
            .all(|value| value.is_finite() && value > 0.0)
            || operation.heat_duty_j[0] > operation.heat_duty_j[1]
        {
            return Err(InvalidOperation);
        }
        if operation.temperature_k < reactor.domain().temperature_k[0]
            || operation.temperature_k > reactor.domain().temperature_k[1]
        {
            return Err(Combustion(CombustionError::OutsideDomain));
        }
        let mut parameters = Encoder::new();
        parameters.field(reactor.configuration_digest().as_bytes());
        parameters.field(weights.digest().as_bytes());
        parameters.field(&caloric.identity_bytes());
        for value in [operation.temperature_k, operation.pressure_pa] {
            parameters.field(&value.to_bits().to_le_bytes());
        }
        for value in operation.heat_duty_j {
            parameters.field(&value.to_le_bytes());
        }
        let card = bind_card(
            &source,
            "forl.network.combustion-card.provisional.v1",
            &parameters.into_bytes(),
        )
        .map_err(Network)?;
        let reactor = reactor
            .rebind(layout, card.unit_card().clone())
            .map_err(Combustion)?;
        let spec = KernelSpec {
            card,
            rung: Rung::L1,
            inlet_count: 2,
            outlet_count: 1,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate().map_err(Network)?;
        Ok(Self {
            spec,
            reactor,
            weights,
            caloric,
            operation,
        })
    }

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<CombustionKernelRun, UtilitiesKernelError> {
        use UtilitiesKernelError::*;
        check_inputs(&self.spec, layout, inputs, opening_holdup).map_err(Network)?;
        let reference = self.spec.card.reference();
        check_flow_inlets(layout, inputs, reference).map_err(Network)?;
        let feed = StreamInventory::mix(
            layout,
            &[inputs[0].inventory.clone(), inputs[1].inventory.clone()],
        )
        .map_err(|error| Network(NetworkKernelError::Inventory(error)))?;
        let products = self
            .reactor
            .run(layout, &feed, self.operation.temperature_k)
            .map_err(Combustion)?;
        let enthalpy = self
            .caloric
            .evaluate(
                layout,
                &products.effluent,
                self.weights,
                self.operation.temperature_k,
                self.operation.pressure_pa,
                CaloricPhase::Vapor,
            )
            .map_err(Caloric)?
            .enthalpy;
        let required_j = i64::try_from(
            i128::from(enthalpy.flow_enthalpy_on(reference).map_err(Reference)?)
                - i128::from(inputs[0].flow_enthalpy_on(reference).map_err(Reference)?)
                - i128::from(inputs[1].flow_enthalpy_on(reference).map_err(Reference)?),
        )
        .map_err(|_| Overflow)?;
        let used =
            LimitUse::heat_duty(required_j, self.operation.heat_duty_j).map_err(|allowed_j| {
                DutyOutsideRange {
                    required_j,
                    allowed_j,
                }
            })?;
        let mut output = KernelOutput::transfer(vec![ProcessStream {
            inventory: products.effluent.clone(),
            enthalpy,
        }]);
        output.heat_into_unit_j = required_j;
        output.limits.extend(used);
        output.reaction_extents = products.extents.clone();
        Ok(CombustionKernelRun { output, products })
    }
}

impl UnitKernel for CombustionKernel<'_> {
    type Error = UtilitiesKernelError;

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

    fn molecular_model<'a>(&'a self, output: &'a KernelOutput) -> MolecularModel<'a> {
        MolecularModel::Reactions {
            matrix: self.reactor.reactions(),
            extents: &output.reaction_extents,
        }
    }
}
