//! L1 reforming of actual naphtha with explicit hydrogen and catalyst coke. The caller supplies its curves; the reformer
//! tested against plants is [`super::published::reactors`].
//!
//! Inlet 0 is characterized P/N/A naphtha and inlet 1 is declared recycle gas.
//! Whole-component routing produces reformate, hydrogen-rich gas and LPG.
//! This supplied separation is not a flash calculation. The closing WAIT is
//! the declared interval outlet/solid temperature, including coke deactivation.
//!
//! Actual opening coke internal energy survives every evaluation. Closing coke
//! uses a separate supplied solid caloric law, and the required heat includes
//! its change in stored energy. Fixed catalyst support and wall thermal inertia,
//! kinetic residence time and octane FOPDT dynamics are outside this quasi-steady
//! development model. Neither its response surfaces nor calorics are qualified.

use super::limits::LimitUse;
use super::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, Encoder, EnergyCard,
    EnergyReferenceMismatch, FlowEnthalpyPort, KernelOutput, KernelSpec, MolecularModel,
    NetworkKernelError, ProcessHoldup, ProcessStream, Rung, StoredEnergyPort, StreamInventory,
    UnitKernel, bind_card, check_flow_inlets, check_inputs,
};
use crate::reformer::{ReformerCard, ReformerError, ReformerProducts};
use forl_balance::attributed_reaction::ReactionCoordinate;
use forl_stream::InventoryError;
use forl_thermo_bridge::EnthalpyError;
use forl_thermo_bridge::caloric::{CaloricError, CaloricPackage, CaloricPhase};
use forl_thermo_bridge::solid::SolidCaloricCard;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReformerOperation {
    pub ron_target: f64,
    pub pressure_pa: f64,
    /// Inclusive signed joules over this complete accounting interval.
    pub heat_duty_j: [i64; 2],
}

/// Disjoint defined-species rosters. Hydrogen must belong to gas; coke and
/// P/N/A feed components cannot belong to either roster. Remaining fluid rows
/// and free traces stay in reformate. There is no fractional species split.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReformerRouting {
    pub gas_components: Vec<ComponentIx>,
    pub lpg_components: Vec<ComponentIx>,
}

#[derive(Debug, PartialEq)]
pub enum ReformerKernelError {
    InvalidOperation,
    SourceCardMismatch,
    DuplicateRoute(ComponentIx),
    RouteNotDefinedSpecies(ComponentIx),
    ForbiddenRoute(ComponentIx),
    HydrogenNotInGas,
    MissingProductRoute(ComponentIx),
    UnexpectedRecycleComponent(ComponentIx),
    RecycleContainsTrace,
    EmptyCokeEnergy(i64),
    DutyOutsideRange {
        required_j: i64,
        allowed_j: [i64; 2],
    },
    Overflow,
    Reference(EnergyReferenceMismatch),
    Network(NetworkKernelError),
    Reformer(ReformerError),
    Inventory(InventoryError),
    Caloric(CaloricError),
    Enthalpy(EnthalpyError),
}

impl ReformerKernelError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidOperation
            | Self::SourceCardMismatch
            | Self::DuplicateRoute(_)
            | Self::RouteNotDefinedSpecies(_)
            | Self::ForbiddenRoute(_)
            | Self::HydrogenNotInGas
            | Self::MissingProductRoute(_) => Some(902),
            Self::UnexpectedRecycleComponent(_)
            | Self::RecycleContainsTrace
            | Self::DutyOutsideRange { .. } => Some(106),
            Self::EmptyCokeEnergy(_) => Some(103),
            Self::Overflow
            | Self::Inventory(InventoryError::Overflow)
            | Self::Enthalpy(EnthalpyError::Overflow) => Some(102),
            Self::Reference(_) | Self::Enthalpy(EnthalpyError::Reference(_)) => Some(924),
            Self::Network(error) => error.refusal_code(),
            Self::Reformer(error) => error.refusal_code(),
            Self::Caloric(error) => error.refusal_code(),
            Self::Inventory(_) => None,
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Reference(_)
            | Self::Enthalpy(EnthalpyError::Reference(_))
            | Self::Caloric(CaloricError::Reference(_))
            | Self::Caloric(CaloricError::Enthalpy(EnthalpyError::Reference(_))) => {
                Some(EnergyReferenceMismatch::SUBCASE)
            }
            Self::Network(error) => error.subcase(),
            Self::Reformer(error) => error.subcase(),
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Network(error) => error.raised_by(),
            Self::Reformer(error) => error.raised_by(),
            Self::Inventory(_) | Self::Reference(_) => "forl-stream",
            Self::Caloric(_) | Self::Enthalpy(_) => "forl-thermo-bridge",
            _ => "forl-unitops",
        }
    }
}

impl std::fmt::Display for ReformerKernelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for ReformerKernelError {}

#[derive(Debug)]
pub struct ReformerKernelRun {
    pub output: KernelOutput,
    pub products: ReformerProducts,
}

pub struct ReformerKernel<'a> {
    spec: KernelSpec,
    reactor: ReformerCard,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
    coke_caloric: SolidCaloricCard,
    gases: BTreeSet<ComponentIx>,
    lpg: BTreeSet<ComponentIx>,
    operation: ReformerOperation,
}

impl<'a> ReformerKernel<'a> {
    /// Bind every reaction, surface, weight, fluid/solid caloric, route and
    /// operating parameter into the immutable energy/reaction card identity.
    /// Outlets are reformate, gas and LPG; holdup 0 is actual catalyst coke.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        layout: &ComponentLayout,
        source_card: EnergyCard,
        reactor: ReformerCard,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        coke_caloric: SolidCaloricCard,
        routing: ReformerRouting,
        operation: ReformerOperation,
    ) -> Result<Self, ReformerKernelError> {
        use ReformerKernelError::*;
        if source_card.unit_card() != reactor.reactions().card() {
            return Err(SourceCardMismatch);
        }
        for actual in [caloric.reference(), coke_caloric.reference()] {
            if source_card.reference() != actual {
                return Err(Reference(EnergyReferenceMismatch {
                    expected: source_card.reference(),
                    actual,
                }));
            }
        }
        if !operation.ron_target.is_finite()
            || !operation.pressure_pa.is_finite()
            || operation.pressure_pa <= 0.0
            || operation.heat_duty_j[0] > operation.heat_duty_j[1]
        {
            return Err(InvalidOperation);
        }
        let mut routes = BTreeSet::new();
        let mut admit =
            |components: Vec<ComponentIx>| -> Result<BTreeSet<ComponentIx>, ReformerKernelError> {
                let mut result = BTreeSet::new();
                for component in components {
                    if component == reactor.coke_component()
                        || reactor.feed_classes().contains_key(&component)
                    {
                        return Err(ForbiddenRoute(component));
                    }
                    if !matches!(
                        layout.slots().iter().find(|(ix, _)| *ix == component),
                        Some((_, ComponentKind::DefinedSpecies { .. }))
                    ) {
                        return Err(RouteNotDefinedSpecies(component));
                    }
                    if !routes.insert(component) {
                        return Err(DuplicateRoute(component));
                    }
                    result.insert(component);
                }
                Ok(result)
            };
        let gases = admit(routing.gas_components)?;
        let lpg = admit(routing.lpg_components)?;
        if !gases.contains(&reactor.hydrogen()) {
            return Err(HydrogenNotInGas);
        }
        for (index, coordinate) in reactor.reactions().coordinates().iter().enumerate() {
            if let ReactionCoordinate::Species(component) = coordinate
                && !gases.contains(component)
                && !lpg.contains(component)
                && reactor
                    .reactions()
                    .reactions()
                    .iter()
                    .any(|reaction| reaction.coefficients[index] > 0)
            {
                return Err(MissingProductRoute(*component));
            }
        }
        let mut parameters = Encoder::new();
        parameters.field(reactor.reactions().digest().as_bytes());
        parameters.field(reactor.configuration_digest().as_bytes());
        parameters.field(weights.digest().as_bytes());
        parameters.field(&caloric.identity_bytes());
        parameters.field(&coke_caloric.identity_bytes());
        for roster in [&gases, &lpg] {
            parameters.field(&(roster.len() as u64).to_le_bytes());
            for component in roster {
                parameters.field(&component.0.to_le_bytes());
            }
        }
        for value in [operation.ron_target, operation.pressure_pa] {
            parameters.field(&value.to_bits().to_le_bytes());
        }
        for value in operation.heat_duty_j {
            parameters.field(&value.to_le_bytes());
        }
        let card = bind_card(
            &source_card,
            "forl.network.reformer-card.provisional.v1",
            &parameters.into_bytes(),
        )
        .map_err(Network)?;
        let reactor = reactor
            .rebind(layout, card.unit_card().clone())
            .map_err(Reformer)?;
        let spec = KernelSpec {
            card,
            rung: Rung::L1,
            inlet_count: 2,
            outlet_count: 3,
            holdup_count: 1,
            sink_count: 0,
        };
        spec.validate().map_err(Network)?;
        Ok(Self {
            spec,
            reactor,
            weights,
            caloric,
            coke_caloric,
            gases,
            lpg,
            operation,
        })
    }

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<ReformerKernelRun, ReformerKernelError> {
        use ReformerKernelError::*;
        check_inputs(&self.spec, layout, inputs, opening_holdup).map_err(Network)?;
        let reference = self.spec.card.reference();
        check_flow_inlets(layout, inputs, reference).map_err(Network)?;
        for &component in inputs[1].inventory.rows().keys() {
            if !self.gases.contains(&component) {
                return Err(UnexpectedRecycleComponent(component));
            }
        }
        if inputs[1]
            .inventory
            .traces()
            .values()
            .any(|&amount| amount != 0)
        {
            return Err(RecycleContainsTrace);
        }
        let opening = &opening_holdup[0];
        let opening_j = opening.stored_energy_on(reference).map_err(Reference)?;
        let opening_elements = opening.inventory.elements(layout).map_err(Inventory)?;
        if opening_elements.ash_ug == 0
            && opening_elements
                .atoms_nmol
                .iter()
                .all(|&amount| amount == 0)
            && opening_j != 0
        {
            return Err(EmptyCokeEnergy(opening_j));
        }
        let products = self
            .reactor
            .run(
                layout,
                self.weights,
                &inputs[0].inventory,
                &inputs[1].inventory,
                &opening.inventory,
                self.operation.ron_target,
            )
            .map_err(Reformer)?;
        let destination = |component: &ComponentIx| {
            if self.gases.contains(component) {
                1
            } else if self.lpg.contains(component) {
                2
            } else {
                0
            }
        };
        let mut outlets = Vec::with_capacity(3);
        let mut outlet_j = 0i128;
        for port in 0..3 {
            let inventory = StreamInventory::new(
                layout,
                products
                    .effluent
                    .rows()
                    .iter()
                    .filter(|(component, _)| destination(component) == port)
                    .map(|(&component, &amount)| (component, amount)),
                products
                    .effluent
                    .traces()
                    .iter()
                    .filter(|_| port == 0)
                    .map(|(&account, &amount)| (account, amount)),
            )
            .map_err(Inventory)?;
            let enthalpy = self
                .caloric
                .evaluate(
                    layout,
                    &inventory,
                    self.weights,
                    products.report.closing_wait_k,
                    self.operation.pressure_pa,
                    if port == 0 {
                        CaloricPhase::Liquid
                    } else {
                        CaloricPhase::Vapor
                    },
                )
                .map_err(Caloric)?
                .enthalpy;
            outlet_j = outlet_j
                .checked_add(i128::from(
                    enthalpy.flow_enthalpy_on(reference).map_err(Reference)?,
                ))
                .ok_or(Overflow)?;
            outlets.push(ProcessStream {
                inventory,
                enthalpy,
            });
        }
        let closing = self
            .coke_caloric
            .evaluate(
                layout,
                &products.closing_coke,
                self.weights,
                products.report.closing_wait_k,
                self.operation.pressure_pa,
            )
            .map_err(Caloric)?;
        let closing_j = closing
            .internal_energy
            .stored_energy_on(reference)
            .map_err(Reference)?;
        let mut inlet_j = 0i128;
        for inlet in inputs {
            inlet_j = inlet_j
                .checked_add(i128::from(
                    inlet.flow_enthalpy_on(reference).map_err(Reference)?,
                ))
                .ok_or(Overflow)?;
        }
        // Fixed external reactor boundary: there is no piston/shaft work.
        // Preserve actual opening U; reevaluating it at the closing WAIT would
        // silently erase the heat needed to warm accumulated coke.
        let duty = outlet_j
            .checked_sub(inlet_j)
            .and_then(|value| value.checked_add(i128::from(closing_j)))
            .and_then(|value| value.checked_sub(i128::from(opening_j)))
            .ok_or(Overflow)?;
        let duty_j = i64::try_from(duty).map_err(|_| Overflow)?;
        let used =
            LimitUse::heat_duty(duty_j, self.operation.heat_duty_j).map_err(|allowed_j| {
                DutyOutsideRange {
                    required_j: duty_j,
                    allowed_j,
                }
            })?;
        let mut output = KernelOutput::transfer(outlets);
        output.closing_holdup.push(ProcessHoldup {
            inventory: products.closing_coke.clone(),
            energy: closing.internal_energy,
        });
        output.heat_into_unit_j = duty_j;
        output.limits.extend(used);
        output.apportionment_receipts = products.receipts.clone();
        output.reaction_extents = products.extents.clone();
        Ok(ReformerKernelRun { output, products })
    }
}

impl UnitKernel for ReformerKernel<'_> {
    type Error = ReformerKernelError;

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
        MolecularModel::AttributedReactions {
            card: self.reactor.reactions(),
            extents: &output.reaction_extents,
        }
    }
}
